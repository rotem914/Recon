//! A recording's two sounds, as Windows hands them over (the plan's 3.5): the microphone, and
//! the computer's own sound, which is the default output listened to. Each is a stream of
//! packets, and each packet says when its first sample was, on the clock the pictures are
//! stamped by.
//!
//! Both are asked for one fixed form, 48 kHz in stereo, with Windows doing the conversion; a
//! source that refuses it is opened in its own form. The microphone is opened as any program
//! opens one, never as a call does: opened as a call, Windows turns every other sound down,
//! which is the very sound being recorded.

use std::marker::PhantomData;

use windows::core::{Interface, GUID, HRESULT};
use windows::Win32::Devices::FunctionDiscovery::{
    PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE, PROPERTYKEY, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eRender, AudioCategory_Communications,
    AudioClientProperties, IAudioCaptureClient, IAudioClient, IAudioClient2, IAudioClock,
    IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, PKEY_AudioEndpoint_FormFactor,
    AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY, AUDCLNT_BUFFERFLAGS_SILENT,
    AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
    AUDCLNT_STREAMOPTIONS_NONE, DEVICE_STATE_ACTIVE, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    WAVEFORMATEXTENSIBLE_0,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// The form both sounds are asked for.
pub const RATE: u32 = 48_000;

/// How much sound a stream holds for its reader before the oldest is lost: a fifth of a
/// second, in ten-millionths.
const HELD: i64 = 2_000_000;

/// The names Windows gives a form of samples, written out so that only the sound's own part
/// of the bindings is wanted.
#[cfg(test)]
const PLAIN: u16 = 1;
const FLOAT: u16 = 3;
const LONG: u16 = 0xFFFE;
const PLAIN_KIND: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
const FLOAT_KIND: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

/// Windows' own way of talking to devices, on this thread. Everything made with it borrows it,
/// so none of it outlives it. It is started on a thread of the sound's own, never the
/// window's: a thread that already talks to Windows the window's way is refused it.
pub struct Com {
    _this_thread: PhantomData<*const ()>,
}

impl Com {
    pub fn start() -> Result<Com, String> {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .ok()
            .map_err(|err| format!("this thread's COM: {err}"))?;
        Ok(Com {
            _this_thread: PhantomData,
        })
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

/// Which of the two sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Microphone,
    /// The computer's own sound: the default output, listened to.
    Computer,
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Source::Microphone => "the microphone",
            Source::Computer => "the computer's sound",
        })
    }
}

/// The form samples come in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub rate: u32,
    pub channels: u16,
    /// How many bits a sample takes in memory.
    pub bits: u16,
    pub float: bool,
}

impl Form {
    /// What both sounds are asked for, whatever the device runs at.
    pub const FIXED: Form = Form {
        rate: RATE,
        channels: 2,
        bits: 32,
        float: true,
    };

    /// The form a description of Windows' names.
    ///
    /// # Safety
    /// `wave` points at a description Windows handed over, its long part behind it when it
    /// says it has one.
    pub(super) unsafe fn of(wave: *const WAVEFORMATEX) -> Form {
        let plain = wave.read_unaligned();
        let float = match plain.wFormatTag {
            FLOAT => true,
            LONG if plain.cbSize >= 22 => {
                let kind = (wave as *const WAVEFORMATEXTENSIBLE)
                    .read_unaligned()
                    .SubFormat;
                kind == FLOAT_KIND
            }
            _ => false,
        };
        Form {
            rate: plain.nSamplesPerSec,
            channels: plain.nChannels,
            bits: plain.wBitsPerSample,
            float,
        }
    }

    /// The same as Windows is told it.
    fn wave(self) -> WAVEFORMATEXTENSIBLE {
        let frame = self.channels * (self.bits / 8);
        WAVEFORMATEXTENSIBLE {
            Format: WAVEFORMATEX {
                wFormatTag: LONG,
                nChannels: self.channels,
                nSamplesPerSec: self.rate,
                nAvgBytesPerSec: self.rate * u32::from(frame),
                nBlockAlign: frame,
                wBitsPerSample: self.bits,
                cbSize: 22,
            },
            Samples: WAVEFORMATEXTENSIBLE_0 {
                wValidBitsPerSample: self.bits,
            },
            // Left and right for two, the first for one; more than two are not asked for.
            dwChannelMask: if self.channels == 1 { 0x4 } else { 0x3 },
            SubFormat: if self.float { FLOAT_KIND } else { PLAIN_KIND },
        }
    }

    /// How many bytes one moment of sound takes, all its channels together.
    pub fn frame(self) -> usize {
        usize::from(self.channels) * usize::from(self.bits / 8)
    }

    /// The first channel of a packet's bytes, each sample from -1 to 1, added to `into`. A
    /// form this does not read gives silence.
    pub fn first_channel(self, bytes: &[u8], into: &mut Vec<f32>) {
        let frame = self.frame().max(1);
        into.extend(
            bytes
                .chunks_exact(frame)
                .map(|one| match (self.float, self.bits) {
                    (true, 32) => f32::from_le_bytes([one[0], one[1], one[2], one[3]]),
                    (false, 16) => f32::from(i16::from_le_bytes([one[0], one[1]])) / 32_768.0,
                    (false, 24) => {
                        (i32::from_le_bytes([0, one[0], one[1], one[2]]) >> 8) as f32 / 8_388_608.0
                    }
                    (false, 32) => {
                        i32::from_le_bytes([one[0], one[1], one[2], one[3]]) as f32
                            / 2_147_483_648.0
                    }
                    _ => 0.0,
                }),
        );
    }
}

impl std::fmt::Display for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} Hz, {} channels, {} bits{}",
            self.rate,
            self.channels,
            self.bits,
            if self.float { " in floating point" } else { "" }
        )
    }
}

/// Why a source was not opened, with Windows' own number for it: a refused form, a device in
/// another program's sole use and a microphone the privacy settings keep shut are different
/// numbers, and are told apart by whoever shows them.
#[derive(Debug)]
pub struct Refused {
    pub code: HRESULT,
    pub what: String,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: 0x{:08X}", self.what, self.code.0 as u32)
    }
}

fn refused(what: &str) -> impl Fn(windows::core::Error) -> Refused + '_ {
    move |err| Refused {
        code: err.code(),
        what: format!("{what}: {}", err.message()),
    }
}

/// One device that takes sound in or gives it out.
pub struct Device<'c> {
    device: IMMDevice,
    pub name: String,
    /// What it hangs on, as Windows names it: USB, BTHENUM for Bluetooth, HDAUDIO.
    pub bus: String,
    /// What kind of thing Windows takes it for, by its own number.
    pub kind: u32,
    _com: PhantomData<&'c Com>,
}

fn flow(source: Source) -> windows::Win32::Media::Audio::EDataFlow {
    match source {
        Source::Microphone => eCapture,
        Source::Computer => eRender,
    }
}

fn enumerator() -> Result<IMMDeviceEnumerator, Refused> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
        .map_err(refused("Windows' list of sound devices"))
}

impl<'c> Device<'c> {
    fn new(device: IMMDevice) -> Device<'c> {
        let said = |key: &PROPERTYKEY| {
            unsafe {
                device
                    .OpenPropertyStore(STGM_READ)
                    .and_then(|store| store.GetValue(key))
            }
            .map(|value| value.to_string())
            .unwrap_or_default()
        };
        Device {
            name: said(&PKEY_Device_FriendlyName),
            bus: said(&PKEY_Device_EnumeratorName),
            kind: said(&PKEY_AudioEndpoint_FormFactor)
                .parse()
                .unwrap_or(u32::MAX),
            device,
            _com: PhantomData,
        }
    }

    /// Every device of a kind that is plugged in and switched on.
    pub fn all(_com: &'c Com, source: Source) -> Result<Vec<Device<'c>>, Refused> {
        unsafe {
            let found = enumerator()?
                .EnumAudioEndpoints(flow(source), DEVICE_STATE_ACTIVE)
                .map_err(refused("the devices listed"))?;
            let count = found.GetCount().map_err(refused("the devices counted"))?;
            (0..count)
                .map(|n| {
                    found
                        .Item(n)
                        .map(Device::new)
                        .map_err(refused("a device of the list"))
                })
                .collect()
        }
    }

    /// The one Windows uses when a program names none. No device at all is refused with a
    /// number of its own, 0x80070490.
    pub fn usual(_com: &'c Com, source: Source) -> Result<Device<'c>, Refused> {
        unsafe { enumerator()?.GetDefaultAudioEndpoint(flow(source), eConsole) }
            .map(Device::new)
            .map_err(refused("the device Windows uses by default"))
    }

    /// The one Windows keeps for calls. Never the product's: it is here for the check that
    /// shows what opening a microphone as a call does.
    pub fn for_calls(_com: &'c Com, source: Source) -> Result<Device<'c>, Refused> {
        unsafe { enumerator()?.GetDefaultAudioEndpoint(flow(source), eCommunications) }
            .map(Device::new)
            .map_err(refused("the device Windows uses for calls"))
    }

    /// Windows' own name for the device, the same for as long as it is plugged in: by it a
    /// listener tells when another device has taken this one's place.
    pub fn id(&self) -> Option<String> {
        unsafe {
            let raw = self.device.GetId().ok()?;
            let id = raw.to_string().ok();
            CoTaskMemFree(Some(raw.0 as *const _));
            id
        }
    }

    /// One of its ways of being used.
    pub(super) fn activate<T: Interface>(&self) -> Result<T, Refused> {
        unsafe { self.device.Activate(CLSCTX_ALL, None) }.map_err(refused(&self.name))
    }

    /// The form the device itself runs at, and how long one of its turns is, in
    /// ten-millionths of a second.
    pub fn runs_at(&self) -> Result<(Form, i64), Refused> {
        let client: IAudioClient = self.activate()?;
        unsafe {
            let wave = client
                .GetMixFormat()
                .map_err(refused("the device's own form"))?;
            let form = Form::of(wave);
            CoTaskMemFree(Some(wave as *const _));
            let mut turn = 0;
            client
                .GetDevicePeriod(Some(&mut turn), None)
                .map_err(refused("the device's turn"))?;
            Ok((form, turn))
        }
    }
}

/// What a source is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// 48 kHz in stereo, Windows converting from whatever the device runs at.
    Fixed,
    /// The device's own form, as it is.
    Own,
}

/// How a microphone is opened. Never as a call in the product: it is here for the check that
/// shows what that would do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum As {
    AnyProgram,
    Call,
}

/// One packet of sound.
pub struct Packet<'a> {
    pub frames: u32,
    /// When its first sample was, on Windows' clock in ten-millionths of a second.
    pub stamp: i64,
    /// Windows says it holds nothing: its bytes are not to be read, and none are given.
    pub silent: bool,
    /// Sound was lost between the packet before and this one.
    pub after_a_gap: bool,
    /// Windows says its stamp is not to be trusted.
    pub stamp_wrong: bool,
    pub bytes: &'a [u8],
}

/// A source, open and listening.
pub struct Stream<'c> {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    clock: Option<IAudioClock>,
    wakes: HANDLE,
    pub form: Form,
    _com: PhantomData<&'c Com>,
}

impl<'c> Stream<'c> {
    /// Opens a source in the fixed form, or in its own.
    pub fn open(
        device: &Device<'c>,
        source: Source,
        shape: Shape,
        how: As,
    ) -> Result<Stream<'c>, Refused> {
        match shape {
            Shape::Fixed => Self::open_as(device, source, Some(Form::FIXED), true, how),
            Shape::Own => Self::open_as(device, source, None, false, how),
        }
    }

    /// Opens a source in a named form, or with none named in its own, and with `converting`
    /// lets Windows turn whatever the device runs at into it.
    pub(super) fn open_as(
        device: &Device<'c>,
        source: Source,
        form: Option<Form>,
        converting: bool,
        how: As,
    ) -> Result<Stream<'c>, Refused> {
        let client: IAudioClient = device.activate()?;
        unsafe {
            if how == As::Call {
                let call = AudioClientProperties {
                    cbSize: std::mem::size_of::<AudioClientProperties>() as u32,
                    bIsOffload: false.into(),
                    eCategory: AudioCategory_Communications,
                    Options: AUDCLNT_STREAMOPTIONS_NONE,
                };
                client
                    .cast::<IAudioClient2>()
                    .and_then(|client| client.SetClientProperties(&call))
                    .map_err(refused("opened as a call"))?;
            }
            let mut ways = AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
            if source == Source::Computer {
                ways |= AUDCLNT_STREAMFLAGS_LOOPBACK;
            }
            if converting {
                ways |=
                    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            }
            let own = client
                .GetMixFormat()
                .map_err(refused("the device's own form"))?;
            let (asked, opened) = match form {
                Some(form) => {
                    let wave = form.wave();
                    let opened = client.Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        ways,
                        HELD,
                        0,
                        &wave as *const WAVEFORMATEXTENSIBLE as *const WAVEFORMATEX,
                        None,
                    );
                    (form, opened)
                }
                None => (
                    Form::of(own),
                    client.Initialize(AUDCLNT_SHAREMODE_SHARED, ways, HELD, 0, own, None),
                ),
            };
            CoTaskMemFree(Some(own as *const _));
            opened.map_err(refused(&format!("{source} opened at {asked}")))?;
            let wakes =
                CreateEventW(None, false, false, None).map_err(refused("a way to be woken"))?;
            let made: windows::core::Result<IAudioCaptureClient> = client
                .SetEventHandle(wakes)
                .and_then(|()| client.GetService());
            let capture = match made {
                Ok(capture) => capture,
                Err(err) => {
                    let _ = CloseHandle(wakes);
                    return Err(refused("the packets' way out")(err));
                }
            };
            Ok(Stream {
                clock: client.GetService().ok(),
                client,
                capture,
                wakes,
                form: asked,
                _com: PhantomData,
            })
        }
    }

    pub fn start(&self) -> Result<(), Refused> {
        unsafe { self.client.Start() }.map_err(refused("the source started"))
    }

    /// Waits for sound, `wait_ms` at the most, and hands over every packet that is there.
    /// Never without a limit: the computer's sound sends nothing while nothing plays, and
    /// whoever waited for it could not be stopped. Says how many packets there were.
    pub fn read(&self, wait_ms: u32, mut take: impl FnMut(&Packet<'_>)) -> Result<usize, Refused> {
        unsafe {
            if WaitForSingleObject(self.wakes, wait_ms) != WAIT_OBJECT_0 {
                return Ok(0);
            }
            let mut packets = 0;
            while self
                .capture
                .GetNextPacketSize()
                .map_err(refused("the next packet"))?
                > 0
            {
                let (mut bytes, mut frames, mut says) = (std::ptr::null_mut(), 0u32, 0u32);
                let mut stamp = 0u64;
                self.capture
                    .GetBuffer(&mut bytes, &mut frames, &mut says, None, Some(&mut stamp))
                    .map_err(refused("a packet"))?;
                let says = |what: i32| says & what as u32 != 0;
                let silent = says(AUDCLNT_BUFFERFLAGS_SILENT.0) || bytes.is_null();
                take(&Packet {
                    frames,
                    stamp: stamp as i64,
                    silent,
                    after_a_gap: says(AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0),
                    stamp_wrong: says(AUDCLNT_BUFFERFLAGS_TIMESTAMP_ERROR.0),
                    bytes: if silent {
                        &[]
                    } else {
                        std::slice::from_raw_parts(bytes, frames as usize * self.form.frame())
                    },
                });
                self.capture
                    .ReleaseBuffer(frames)
                    .map_err(refused("a packet given back"))?;
                packets += 1;
            }
            Ok(packets)
        }
    }

    /// The sound card's own count of how far the stream has run, in seconds, and the moment
    /// on Windows' clock that count was taken. A second reading of the same clock the packets
    /// count by, for holding the one against the other. `None` where the stream has none.
    pub fn card_says(&self) -> Option<(f64, i64)> {
        let clock = self.clock.as_ref()?;
        unsafe {
            let (mut place, mut moment) = (0u64, 0u64);
            let steps = clock.GetFrequency().ok()?;
            clock.GetPosition(&mut place, Some(&mut moment)).ok()?;
            (steps > 0).then(|| (place as f64 / steps as f64, moment as i64))
        }
    }
}

impl Drop for Stream<'_> {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.wakes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixed_form_is_told_to_windows_as_48_khz_stereo_and_read_back_as_itself() {
        let wave = Form::FIXED.wave();
        let plain = wave.Format;
        assert_eq!(
            (
                { plain.wFormatTag },
                { plain.nChannels },
                { plain.nSamplesPerSec },
                { plain.nBlockAlign },
                { plain.nAvgBytesPerSec },
                { plain.cbSize }
            ),
            (LONG, 2, 48_000, 8, 384_000, 22)
        );
        let back = unsafe { Form::of(&wave as *const WAVEFORMATEXTENSIBLE as *const WAVEFORMATEX) };
        assert_eq!(back, Form::FIXED);
        // A device's own form, sixteen bits and one channel, the short way of saying it.
        let short = WAVEFORMATEX {
            wFormatTag: PLAIN,
            nChannels: 1,
            nSamplesPerSec: 44_100,
            nAvgBytesPerSec: 88_200,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        assert_eq!(
            unsafe { Form::of(&short) },
            Form {
                rate: 44_100,
                channels: 1,
                bits: 16,
                float: false
            }
        );
    }

    #[test]
    fn the_first_channel_is_read_from_every_form_a_device_runs_at() {
        let mut heard = Vec::new();
        // Two channels of floating point: the left is taken, the right left.
        let float: Vec<u8> = [0.5f32, -9.0, -0.25, 9.0]
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        Form::FIXED.first_channel(&float, &mut heard);
        assert_eq!(heard, [0.5, -0.25]);
        // Sixteen bits, one channel: half the way up, and all the way down.
        heard.clear();
        let short = Form {
            rate: 44_100,
            channels: 1,
            bits: 16,
            float: false,
        };
        short.first_channel(&[0x00, 0x40, 0x00, 0x80], &mut heard);
        assert_eq!(heard, [0.5, -1.0]);
        // Twenty-four bits in two channels: a quarter of the way down keeps its sign.
        heard.clear();
        let long = Form {
            rate: 96_000,
            channels: 2,
            bits: 24,
            float: false,
        };
        long.first_channel(&[0x00, 0x00, 0xE0, 0x11, 0x22, 0x33], &mut heard);
        assert_eq!(heard, [-0.25]);
        // A piece too short for one moment of sound is none.
        heard.clear();
        Form::FIXED.first_channel(&[1, 2, 3], &mut heard);
        assert!(heard.is_empty());
        assert_eq!(
            (Form::FIXED.frame(), short.frame(), long.frame()),
            (8, 2, 6)
        );
    }
}
