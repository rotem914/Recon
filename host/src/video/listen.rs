//! The two sources listened to while a recording is made (the plan's 3.5; step S5.8).
//!
//! Each has a thread of its own, which opens the device Windows uses by default, hands every
//! packet on with the moment its first sample was, and opens the device again when it is
//! pulled out or another takes its place. The recorder takes the packets when it is ready
//! for them; no packet waits on the file, and no thread here waits on Windows without a
//! limit, so a recording can always be stopped.
//!
//! The computer's sound is handed on as loud as it was made: Windows gives it as loud as the
//! speakers' volume stands, and that is undone, to the decibel (C29, Rotem's answer of
//! 2026-12-29).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::core::HRESULT;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::{
    AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_E_DEVICE_IN_USE, AUDCLNT_E_UNSUPPORTED_FORMAT,
};

use super::frames::now;
use super::mix::{Frame, RATE};
use super::sound::{As, Com, Device, Form, Refused, Shape, Source, Stream};

/// Windows' clock counts in ten-millionths of a second.
const SECOND: i64 = 10_000_000;

/// A stamp further than this from the moment its packet came is not believed, and the packet
/// is taken to end at the moment it came (3.5).
const UNBELIEVED: i64 = SECOND / 2;

/// The most the speakers' volume is undone by: a thousandfold, 60 dB. Under that the
/// speakers are as good as off, and what is left of the sound is not blown up into noise.
const MOST_UNDONE: f32 = 1_000.0;

/// What the output's own meter has to show for something to be playing.
const PLAYING: f32 = 0.0005;

/// How long the computer's sound may come as nothing while the meter says something plays
/// before it is counted as a stretch gone deaf.
const DEAF_AFTER: Duration = Duration::from_secs(2);

/// Windows' numbers for a device that is not there and for one the privacy settings keep
/// shut.
const NOT_FOUND: HRESULT = HRESULT(0x8007_0490_u32 as i32);
const ACCESS_DENIED: HRESULT = HRESULT(0x8007_0005_u32 as i32);

/// Which sources a recording listens to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sounds {
    pub microphone: bool,
    pub computer: bool,
}

impl Sounds {
    fn wants(self, source: Source) -> bool {
        match source {
            Source::Microphone => self.microphone,
            Source::Computer => self.computer,
        }
    }
}

/// Which of the two a source is, as a number: the place it has in a mixer.
pub fn place(source: Source) -> usize {
    match source {
        Source::Microphone => 0,
        Source::Computer => 1,
    }
}

/// A packet, as the recorder gets it.
pub struct Heard {
    pub source: Source,
    /// When its first sample was, on Windows' clock.
    pub stamp: i64,
    pub frames: Vec<Frame>,
    /// Windows says sound was lost before it.
    pub after_a_gap: bool,
}

/// What a source is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Hearing {
    /// Not listened to in this recording.
    Off,
    Opening,
    Live,
    /// Windows has no such device.
    Absent,
    /// The device is there and cannot be had: pulled out, or in another program's sole use.
    Busy,
    /// Windows' privacy settings keep it shut.
    Blocked,
    /// It runs in a form Recon does not take yet.
    Unread,
}

impl Hearing {
    pub fn of(number: u8) -> Hearing {
        match number {
            1 => Hearing::Opening,
            2 => Hearing::Live,
            3 => Hearing::Absent,
            4 => Hearing::Busy,
            5 => Hearing::Blocked,
            6 => Hearing::Unread,
            _ => Hearing::Off,
        }
    }

    /// Why a source could not be opened, from Windows' own number for it.
    fn refused(code: HRESULT) -> Hearing {
        if code == NOT_FOUND {
            Hearing::Absent
        } else if code == ACCESS_DENIED {
            Hearing::Blocked
        } else if code == AUDCLNT_E_UNSUPPORTED_FORMAT {
            Hearing::Unread
        } else {
            Hearing::Busy
        }
    }
}

impl std::fmt::Display for Hearing {
    /// The words a person would read on the bar. Provisional: no surface shows them before
    /// S5.11.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Hearing::Off => "Off",
            Hearing::Opening => "Starting",
            Hearing::Live => "On",
            Hearing::Absent => "No device",
            Hearing::Busy => "Not available, trying again",
            Hearing::Blocked => "Blocked by Windows' privacy settings",
            Hearing::Unread => "This device's sound is not supported yet",
        })
    }
}

/// What one source's thread did, for whoever judges the recording.
#[derive(Clone, Debug, Default)]
pub struct Listened {
    pub packets: u64,
    /// Packets whose stamp was not believed and was made from the moment they came.
    pub restamped: u64,
    /// How often the device was opened: more than once is a device that went and came back,
    /// or another that took its place.
    pub opened: u32,
    /// Stretches of two seconds or more with something playing and nothing heard of it.
    pub deaf: u32,
    /// The most and the least the speakers' volume was undone by, as a factor.
    pub undone: Option<(f32, f32)>,
    /// The last thing Windows refused, in its own words.
    pub said: Option<String>,
}

struct Shared {
    heard: Mutex<VecDeque<Heard>>,
    stop: AtomicBool,
    /// Packets that end before this moment are let go: heard before the release, or in a
    /// pause.
    from: AtomicI64,
    /// Packets that begin at this moment or after are let go: a pause has begun.
    until: AtomicI64,
    states: [AtomicU8; 2],
    /// Which sources are wanted now (S5.11: the switches on the bar, changed while a
    /// recording runs). A source that is not wanted is not opened at all, so Windows shows
    /// nobody listening to a microphone that is switched off.
    wanted: [AtomicBool; 2],
    /// Whether a source was ever wanted in this recording: only those are said of at the end.
    ever: [AtomicBool; 2],
    /// The loudest sample of each source's last packet, as it is handed on, as an f32's bits.
    levels: [AtomicU32; 2],
}

/// The sources being listened to.
pub struct Ears {
    shared: Arc<Shared>,
    threads: Vec<(Source, std::thread::JoinHandle<Listened>)>,
}

impl Ears {
    /// Starts listening. Nothing is kept of what is heard before `hear_from` is told the
    /// release.
    pub fn open(sounds: Sounds) -> Ears {
        let shared = Arc::new(Shared {
            heard: Mutex::new(VecDeque::new()),
            stop: AtomicBool::new(false),
            from: AtomicI64::new(i64::MAX),
            until: AtomicI64::new(i64::MAX),
            states: [
                AtomicU8::new(Hearing::Off as u8),
                AtomicU8::new(Hearing::Off as u8),
            ],
            wanted: [AtomicBool::new(false), AtomicBool::new(false)],
            ever: [AtomicBool::new(false), AtomicBool::new(false)],
            levels: [AtomicU32::new(0), AtomicU32::new(0)],
        });
        let mut threads = Vec::new();
        // A thread for each source, wanted or not: one that is not wanted opens nothing and
        // waits to be.
        for source in [Source::Microphone, Source::Computer] {
            if sounds.wants(source) {
                shared.wanted[place(source)].store(true, Ordering::SeqCst);
                shared.ever[place(source)].store(true, Ordering::SeqCst);
                shared.states[place(source)].store(Hearing::Opening as u8, Ordering::SeqCst);
            }
            let shared = shared.clone();
            let spawned = std::thread::Builder::new()
                .name(format!("recon-recorder-{}", place(source)))
                .spawn(move || listen(source, &shared));
            if let Ok(thread) = spawned {
                threads.push((source, thread));
            }
        }
        Ears { shared, threads }
    }

    /// Which sources are listened to from now on: a switch thrown while a recording runs.
    pub fn want(&self, sounds: Sounds) {
        for source in [Source::Microphone, Source::Computer] {
            let on = sounds.wants(source);
            self.shared.wanted[place(source)].store(on, Ordering::SeqCst);
            if on {
                self.shared.ever[place(source)].store(true, Ordering::SeqCst);
            }
        }
    }

    /// How loud a source's last packet was at its loudest, of 1.
    pub fn level(&self, source: Source) -> f32 {
        f32::from_bits(self.shared.levels[place(source)].load(Ordering::SeqCst))
    }

    /// The release, or the end of a pause: sound from this moment on is kept.
    pub fn hear_from(&self, moment: i64) {
        self.shared.from.store(moment, Ordering::SeqCst);
        self.shared.until.store(i64::MAX, Ordering::SeqCst);
    }

    /// A pause: sound from this moment on is let go.
    pub fn deaf_from(&self, moment: i64) {
        self.shared.until.store(moment, Ordering::SeqCst);
    }

    /// Every packet that has come since the last time.
    pub fn take(&self) -> Vec<Heard> {
        match self.shared.heard.lock() {
            Ok(mut heard) => heard.drain(..).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn state(&self, source: Source) -> Hearing {
        Hearing::of(self.shared.states[place(source)].load(Ordering::SeqCst))
    }

    /// Stops listening, and says what each source's thread did.
    pub fn close(mut self) -> Vec<(Source, Listened)> {
        self.shared.stop.store(true, Ordering::SeqCst);
        let ever = [
            self.shared.ever[0].load(Ordering::SeqCst),
            self.shared.ever[1].load(Ordering::SeqCst),
        ];
        self.threads
            .drain(..)
            .filter_map(|(source, thread)| Some((source, thread.join().ok()?)))
            .filter(|(source, _)| ever[place(*source)])
            .collect()
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        for (_, thread) in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// Waits, a tenth of a second at a time, so that a stop is heard.
fn rest(shared: &Shared, long: Duration) {
    let until = Instant::now() + long;
    while Instant::now() < until && !shared.stop.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// How much the computer's sound is turned up to be as loud as it was made: what Windows
/// calls the volume in decibels, undone.
pub fn undone(decibels: f32) -> f32 {
    10f32.powf(-decibels / 20.0).clamp(0.0, MOST_UNDONE)
}

/// A packet's bytes in the fixed form, 48 kHz in stereo and floating point, as frames.
fn frames_of(bytes: &[u8], gain: f32) -> Vec<Frame> {
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|one| {
            [
                f32::from_le_bytes([one[0], one[1], one[2], one[3]]) * gain,
                f32::from_le_bytes([one[4], one[5], one[6], one[7]]) * gain,
            ]
        })
        .collect()
}

/// One source's thread.
fn listen(source: Source, shared: &Shared) -> Listened {
    let mut listened = Listened::default();
    let state = |hearing: Hearing| {
        shared.states[place(source)].store(hearing as u8, Ordering::SeqCst);
    };
    let com = match Com::start() {
        Ok(com) => com,
        Err(why) => {
            listened.said = Some(why);
            state(Hearing::Busy);
            return listened;
        }
    };
    let wanted = || shared.wanted[place(source)].load(Ordering::SeqCst);
    while !shared.stop.load(Ordering::SeqCst) {
        if !wanted() {
            // Switched off: nothing is open, and nothing is heard of it.
            state(Hearing::Off);
            shared.levels[place(source)].store(0, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        if Hearing::of(shared.states[place(source)].load(Ordering::SeqCst)) == Hearing::Off {
            state(Hearing::Opening);
        }
        let opened = Device::usual(&com, source).and_then(|device| {
            let stream = Stream::open(&device, source, Shape::Fixed, As::AnyProgram)?;
            stream.start()?;
            Ok((device, stream))
        });
        let (device, stream) = match opened {
            Ok(opened) => opened,
            Err(Refused { code, what }) => {
                listened.said = Some(format!("{what}: 0x{:08X}", code.0 as u32));
                state(Hearing::refused(code));
                rest(shared, Duration::from_secs(1));
                continue;
            }
        };
        debug_assert_eq!(stream.form, Form::FIXED);
        listened.opened += 1;
        state(Hearing::Live);
        let id = device.id();
        // Only the computer's sound has a volume to undo and a meter to be held against.
        let (volume, meter) = match source {
            Source::Computer => (
                device.activate::<IAudioEndpointVolume>().ok(),
                device.activate::<IAudioMeterInformation>().ok(),
            ),
            Source::Microphone => (None, None),
        };
        let gain_now = || match &volume {
            Some(volume) => unsafe { volume.GetMasterVolumeLevel() }.map_or(1.0, undone),
            None => 1.0,
        };
        let mut gain = gain_now();
        let mut looked = Instant::now();
        let mut heard_at = Instant::now();
        let mut deaf = false;
        loop {
            if shared.stop.load(Ordering::SeqCst) || !wanted() {
                break;
            }
            let mut nothing = true;
            let read = stream.read(50, |packet| {
                let came = now();
                let length = i64::from(packet.frames) * SECOND / RATE;
                let mut stamp = packet.stamp;
                if packet.stamp_wrong || (stamp - came).abs() > UNBELIEVED {
                    stamp = came - length;
                    listened.restamped += 1;
                }
                listened.packets += 1;
                let frames = if packet.silent {
                    vec![[0.0; 2]; packet.frames as usize]
                } else {
                    frames_of(packet.bytes, gain)
                };
                if frames
                    .iter()
                    .any(|frame| frame[0] != 0.0 || frame[1] != 0.0)
                {
                    nothing = false;
                }
                let loudest = frames.iter().fold(0.0f32, |most, frame| {
                    most.max(frame[0].abs()).max(frame[1].abs())
                });
                shared.levels[place(source)].store(loudest.to_bits(), Ordering::SeqCst);
                if stamp + length <= shared.from.load(Ordering::SeqCst)
                    || stamp >= shared.until.load(Ordering::SeqCst)
                {
                    return;
                }
                if let Ok(mut heard) = shared.heard.lock() {
                    heard.push_back(Heard {
                        source,
                        stamp,
                        frames,
                        after_a_gap: packet.after_a_gap,
                    });
                }
            });
            if !nothing {
                heard_at = Instant::now();
                deaf = false;
            }
            // Followed as it moves: a slider dragged is undone within a packet or two.
            gain = gain_now();
            if let Err(Refused { code, what }) = read {
                listened.said = Some(format!("{what}: 0x{:08X}", code.0 as u32));
                state(
                    if code == AUDCLNT_E_DEVICE_INVALIDATED || code == AUDCLNT_E_DEVICE_IN_USE {
                        Hearing::Busy
                    } else {
                        Hearing::refused(code)
                    },
                );
                break;
            }
            if looked.elapsed() >= Duration::from_secs(1) {
                looked = Instant::now();
                // Another device has taken its place: the old one raises no error, it only
                // goes quiet (3.5).
                let usual = Device::usual(&com, source)
                    .ok()
                    .and_then(|usual| usual.id());
                if usual != id {
                    state(Hearing::Opening);
                    break;
                }
                if volume.is_some() {
                    let (least, most) = listened.undone.unwrap_or((gain, gain));
                    listened.undone = Some((least.min(gain), most.max(gain)));
                }
                // Something plays, by the output's own meter, and nothing of it is heard.
                let playing = meter
                    .as_ref()
                    .and_then(|meter| unsafe { meter.GetPeakValue() }.ok())
                    .is_some_and(|peak| peak > PLAYING);
                if playing && !deaf && heard_at.elapsed() >= DEAF_AFTER {
                    deaf = true;
                    listened.deaf += 1;
                }
            }
        }
    }
    state(Hearing::Off);
    listened
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speakers_volume_is_undone_to_the_decibel_and_no_further_than_a_thousandfold() {
        // His speakers at 22%, as Windows itself calls it: 22.9 dB down.
        assert!((undone(-22.9) - 13.96).abs() < 0.01);
        assert_eq!(undone(0.0), 1.0);
        // A device that can be turned past full is turned back down.
        assert!((undone(6.0) - 0.501).abs() < 0.001);
        assert_eq!(undone(-96.0), MOST_UNDONE);
        assert_eq!(undone(f32::NEG_INFINITY), MOST_UNDONE);
    }

    #[test]
    fn windows_numbers_are_told_apart_as_no_device_shut_by_privacy_and_not_available() {
        assert_eq!(Hearing::refused(NOT_FOUND), Hearing::Absent);
        assert_eq!(Hearing::refused(ACCESS_DENIED), Hearing::Blocked);
        assert_eq!(Hearing::refused(AUDCLNT_E_DEVICE_IN_USE), Hearing::Busy);
        assert_eq!(
            Hearing::refused(AUDCLNT_E_UNSUPPORTED_FORMAT),
            Hearing::Unread
        );
        let words: Vec<String> = (0..7).map(|n| Hearing::of(n).to_string()).collect();
        for (n, one) in words.iter().enumerate() {
            assert!(!words[..n].contains(one), "said twice: {one}");
        }
    }

    #[test]
    fn a_packet_in_the_fixed_form_is_read_left_and_right_and_turned_up() {
        let mut bytes = Vec::new();
        for sample in [0.25f32, -0.5, 0.125, 0.0] {
            bytes.extend(sample.to_le_bytes());
        }
        assert_eq!(frames_of(&bytes, 2.0), vec![[0.5, -1.0], [0.25, 0.0]]);
    }
}
