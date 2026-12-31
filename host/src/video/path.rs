//! The way from a picture on the graphics card to a file: convert, encode, write (the plan's
//! 3.3). The product will walk this same way with the screen's pictures; the gates walk it with
//! the made ones of `synthetic.rs`. S5.1 lays it, S5.3 judges its sizes, colours and settings.
//!
//! A picture arrives as a BGRA texture, is turned into NV12 by the card, and is handed to the
//! encoder that Windows' sink writer hosts, the card's own where there is one. No pixel comes
//! back to the processor on the way.

use std::cell::OnceCell;
use std::marker::PhantomData;
use std::path::Path;
use std::time::{Duration, Instant};

use windows::core::{Interface, GUID, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0,
    D3D_FEATURE_LEVEL_11_1,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_TYPE,
    DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709, DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1};
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{
    CoTaskMemFree, STGM_CREATE, STGM_READWRITE, STGM_SHARE_DENY_NONE,
};
use windows::Win32::System::Variant::{VARIANT, VT_BOOL, VT_UI4, VT_UI8};
use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;

use super::colour::Nv12;
use super::media::Media;
use super::shrink::Shrinker;
use super::FPS;

/// Media Foundation counts time in ten-millionths of a second.
const SECOND: i64 = 10_000_000;

/// How coarsely an encoder draws, in H.264's own steps of 0 to 51: less is finer, and larger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    /// The frames a player can jump to, each drawn whole.
    pub key: u32,
    /// The pictures between them, each drawn as what changed since the one before.
    pub between: u32,
}

/// Fifteen is the coarsest step at which a key frame is left as it was drawn. From sixteen on
/// the format smooths every key frame across its blocks' edges: the third pixel in from one
/// takes a quarter of its brightness from the fourth, so a letter that ends there jumped for
/// that one picture. A page that stood still flickered at each of them, and at the very top of
/// Windows' own scale of quality too, which ends at sixteen (measured on 2026-12-27).
///
/// The step between is Rotem's pick from S5.3's samples, the same day.
pub const STEPS: Steps = Steps {
    key: 15,
    between: 26,
};

impl Steps {
    /// As Windows wants them, sixteen bits for each kind of picture: the key frames, those
    /// that look back at the one before, and those that look both ways, which are never asked
    /// for.
    fn packed(self) -> u64 {
        u64::from(self.key) | u64::from(self.between) << 16 | u64::from(self.between) << 32
    }

    fn unpacked(from: u64) -> Steps {
        Steps {
            key: from as u32 & 0xffff,
            between: (from >> 16) as u32 & 0xffff,
        }
    }
}

impl std::str::FromStr for Steps {
    type Err = String;

    /// As a command line has them, 15-24.
    fn from_str(text: &str) -> Result<Steps, String> {
        let step = |one: &str| one.parse().ok().filter(|step| *step <= 51);
        text.split_once('-')
            .and_then(|(key, between)| {
                Some(Steps {
                    key: step(key)?,
                    between: step(between)?,
                })
            })
            .ok_or_else(|| format!("steps are two of 0 to 51, written 15-24, not {text}"))
    }
}

impl std::fmt::Display for Steps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} for the key frames, {} between",
            self.key, self.between
        )
    }
}

/// Seconds between the frames a player can jump to. They are nearly the whole of a file while
/// nothing moves, and recordings here are for talking and have to be light: five in place of two
/// took a third off, and a click on the timeline still shows its picture within a quarter of a
/// second at the most, where ten took half of one (measured on 2026-12-27).
pub(super) const KEY_FRAME_EVERY: u32 = 5;

/// How much of its time a card's encoder may take over a picture to make it smaller, of a
/// hundred: all of it. It is still several times faster than a recording needs, and takes an
/// eighth off (measured on 2026-12-27).
pub(super) const UNHURRIED: u32 = 100;

/// The sound's bits a second, enough for speech, which is what a recording here carries. The
/// 192,000 first planned were a third of a still page's file.
const SOUND_BITS: u32 = 96_000;

/// The sound's one shape: this many samples a second, on two sides (the plan's 3.5).
pub const RATE: u32 = 48_000;
pub const CHANNELS: usize = 2;

/// The most a file's picture is across, Rotem's word: one kind of file that plays everywhere
/// (the plan's D3). And the most it is down, from Microsoft's page on what its decoder takes,
/// until a taller one is seen to play (C3).
const MOST_ACROSS: u32 = 4096;
const MOST_DOWN: u32 = 2304;

/// What H.264's level 5.1 lets a file ask of a player in a second, in blocks of sixteen pixels
/// by sixteen. Microsoft's own decoder is documented up to that level (the plan's 3.3).
const BLOCKS_A_SECOND: u32 = 983_040;

/// Where a repeated picture keeps the one it repeats (`Converter::again`).
const REPEATED: GUID = GUID::from_u128(0x5f0c_8f0e_2b7d_4c1a_9d53_7a1e_6b84_c2f7);

/// How long a picture waits for a texture before the encoder is taken for stuck.
const PATIENCE: Duration = Duration::from_secs(10);

/// Names the step a call failed at, since Windows' own words seldom do.
pub(super) trait Step<T> {
    fn step(self, what: &str) -> Result<T, String>;
}

impl<T> Step<T> for windows::core::Result<T> {
    fn step(self, what: &str) -> Result<T, String> {
        self.map_err(|err| format!("{what}: {err}"))
    }
}

/// The part of an area a file keeps: even both ways, as H.264 wants it. An odd area loses its
/// last column or row, rather than gaining one that was never on screen.
pub fn kept(width: u32, height: u32) -> (u32, u32) {
    (width & !1, height & !1)
}

/// What a file holds for an area: the size of its picture, and how many a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub width: u32,
    pub height: u32,
    pub rate: u32,
}

impl Shape {
    /// Pixel for pixel where the area fits, and the whole of it shrunk alike both ways where
    /// it does not.
    pub fn of(width: u32, height: u32) -> Shape {
        let (width, height) = kept(width, height);
        let (most, side) = if u64::from(width) * u64::from(MOST_DOWN)
            >= u64::from(height) * u64::from(MOST_ACROSS)
        {
            (MOST_ACROSS, width)
        } else {
            (MOST_DOWN, height)
        };
        if side <= most {
            return Self::whole(width, height);
        }
        // To the nearest even number.
        let shrunk = |length: u32| {
            let exact = f64::from(length) * f64::from(most) / f64::from(side);
            2 * ((exact / 2.0).round() as u32).max(1)
        };
        Self::whole(shrunk(width), shrunk(height))
    }

    /// An area's own size, whatever it is, at thirty a second or as many as level 5.1 takes.
    fn whole(width: u32, height: u32) -> Shape {
        let (width, height) = kept(width, height);
        let blocks = width.div_ceil(16) * height.div_ceil(16);
        Shape {
            width,
            height,
            rate: FPS.min(BLOCKS_A_SECOND / blocks.max(1)).max(1),
        }
    }

    /// When frame `n` begins. Counted from the start and never added up, so nothing drifts.
    pub fn time(self, n: u32) -> i64 {
        i64::from(n) * SECOND / i64::from(self.rate)
    }

    /// Says on a picture when it is shown and for how long.
    fn stamp(self, sample: &IMFSample, n: u32) -> Result<(), String> {
        unsafe {
            sample
                .SetSampleTime(self.time(n))
                .and_then(|()| sample.SetSampleDuration(self.time(n + 1) - self.time(n)))
        }
        .step("the picture's time")
    }
}

/// The graphics card, opened once and shared by the converter and the encoder.
///
/// It borrows the `Media` it was opened with, and so does everything made from it: the
/// compiler then refuses a `Media` let go while any of them lives. Let go in the wrong order,
/// their release would run after COM has left the thread, the crash the plan's 3.2 warns of.
pub struct Card<'m> {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    manager: IMFDXGIDeviceManager,
    _media: PhantomData<&'m Media>,
}

impl<'m> Card<'m> {
    /// The first card Windows names, which is enough for pictures made here.
    pub fn open(media: &'m Media) -> Result<Self, String> {
        Self::open_on(media, None)
    }

    /// The card that drives a display, which on a machine with two is not always the first
    /// (the plan's 3.2), and its name with it.
    pub fn open_for(media: &'m Media, display: HMONITOR) -> Result<(Self, String), String> {
        unsafe {
            let cards: IDXGIFactory1 = CreateDXGIFactory1().step("the list of graphics cards")?;
            let mut n = 0;
            while let Ok(card) = cards.EnumAdapters1(n) {
                let mut m = 0;
                while let Ok(output) = card.EnumOutputs(m) {
                    if output.GetDesc().is_ok_and(|said| said.Monitor == display) {
                        let name = card
                            .GetDesc1()
                            .map(|said| {
                                String::from_utf16_lossy(&said.Description)
                                    .trim_end_matches('\0')
                                    .to_string()
                            })
                            .unwrap_or_default();
                        let card: IDXGIAdapter = card.cast().step("the display's card")?;
                        return Ok((Self::open_on(media, Some(&card))?, name));
                    }
                    m += 1;
                }
                n += 1;
            }
        }
        Err("no graphics card says it drives that display".to_string())
    }

    pub(super) fn device(&self) -> &ID3D11Device {
        &self.device
    }

    pub(super) fn context(&self) -> &ID3D11DeviceContext {
        &self.context
    }

    fn open_on(_media: &'m Media, card: Option<&IDXGIAdapter>) -> Result<Self, String> {
        unsafe {
            let (mut device, mut context) = (None, None);
            D3D11CreateDevice(
                card,
                // Windows wants the kind left unsaid when the card itself is named.
                if card.is_some() {
                    D3D_DRIVER_TYPE_UNKNOWN
                } else {
                    D3D_DRIVER_TYPE_HARDWARE
                },
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
            .step("the graphics card opened for video")?;
            let device: ID3D11Device = device.ok_or("the graphics card gave no device")?;
            let context = context.ok_or("the graphics card gave no context")?;
            // The sink writer's own threads use this device beside ours.
            let _ = device
                .cast::<ID3D11Multithread>()
                .step("the card shared between threads")?
                .SetMultithreadProtected(true);
            let (mut token, mut manager) = (0, None);
            MFCreateDXGIDeviceManager(&mut token, &mut manager).step("the card's manager made")?;
            let manager: IMFDXGIDeviceManager = manager.ok_or("Windows gave no card manager")?;
            manager
                .ResetDevice(&device, token)
                .step("the card given to its manager")?;
            Ok(Card {
                device,
                context,
                manager,
                _media: PhantomData,
            })
        }
    }

    /// A texture a picture can be put in and the converter can read.
    pub fn picture(&self, width: u32, height: u32) -> Result<ID3D11Texture2D, String> {
        self.texture(width, height, DXGI_FORMAT_B8G8R8A8_UNORM)
    }

    /// A texture that can be drawn into and read from.
    pub(super) fn texture(
        &self,
        width: u32,
        height: u32,
        format: DXGI_FORMAT,
    ) -> Result<ID3D11Texture2D, String> {
        let wanted = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture = None;
        unsafe {
            self.device
                .CreateTexture2D(&wanted, None, Some(&mut texture))
        }
        .step("a texture for the picture")?;
        texture.ok_or_else(|| "the card gave no texture".to_string())
    }

    /// Puts pixels made by the processor into a texture: the made pictures, never the screen's,
    /// which are on the card already. Solid pixels, four bytes each, no gap between rows.
    pub fn put(&self, bgra: &[u8], width: u32, height: u32, texture: &ID3D11Texture2D) {
        assert_eq!(bgra.len(), width as usize * height as usize * 4);
        unsafe {
            self.context
                .UpdateSubresource(texture, 0, None, bgra.as_ptr().cast(), width * 4, 0);
        }
    }
}

/// Turns one BGRA picture into NV12 on the card: BT.709, brightness 16 to 235, stated and not
/// left to the driver, and the driver's own improvements switched off.
pub struct Converter<'m> {
    card_device: ID3D11Device,
    card_context: ID3D11DeviceContext,
    shape: Shape,
    /// For an area the file has smaller; the card then converts one pixel to one.
    shrinker: Option<Shrinker<'m>>,
    device: ID3D11VideoDevice,
    context: ID3D11VideoContext1,
    ways: ID3D11VideoProcessorEnumerator,
    processor: ID3D11VideoProcessor,
    /// Hands out NV12 textures wrapped as samples, and takes each back when the encoder lets
    /// it go, so no texture is written while it is still being read.
    textures: IMFVideoSampleAllocatorEx,
    /// Where a converted picture is read back through, made the first time one is.
    way_back: OnceCell<ID3D11Texture2D>,
    _media: PhantomData<&'m Media>,
}

impl<'m> Converter<'m> {
    /// From pictures of an area's size to pictures of a file's, shrunk first where the file's are
    /// smaller.
    pub fn new(card: &Card<'m>, area: (u32, u32), shape: Shape) -> Result<Self, String> {
        let shrinker = if kept(area.0, area.1) == (shape.width, shape.height) {
            None
        } else {
            Some(Shrinker::new(
                card,
                kept(area.0, area.1),
                (shape.width, shape.height),
            )?)
        };
        Self::writing(
            card,
            area,
            shape,
            shrinker,
            DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
        )
    }

    /// The same converter with the shrinking left to the card, or writing another kind of colour
    /// than BT.709 at 16 to 235, which the file still says it holds. Only a gate asks for
    /// either, to see its checks notice (S5.3).
    pub(super) fn writing(
        card: &Card<'m>,
        area: (u32, u32),
        shape: Shape,
        shrinker: Option<Shrinker<'m>>,
        colour: DXGI_COLOR_SPACE_TYPE,
    ) -> Result<Self, String> {
        let (width, height) = if shrinker.is_some() {
            (shape.width, shape.height)
        } else {
            area
        };
        let rate = DXGI_RATIONAL {
            Numerator: shape.rate,
            Denominator: 1,
        };
        unsafe {
            let device: ID3D11VideoDevice = card.device.cast().step("the card's video device")?;
            let context: ID3D11VideoContext1 =
                card.context.cast().step("the card's video context")?;
            let ways = device
                .CreateVideoProcessorEnumerator(&D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                    InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                    InputFrameRate: rate,
                    InputWidth: width,
                    InputHeight: height,
                    OutputFrameRate: rate,
                    OutputWidth: shape.width,
                    OutputHeight: shape.height,
                    Usage: D3D11_VIDEO_USAGE_OPTIMAL_QUALITY,
                })
                .step("the card's converter described")?;
            let can = ways
                .cast::<ID3D11VideoProcessorEnumerator1>()
                .step("the card's converter asked")?
                .CheckVideoProcessorFormatConversion(
                    DXGI_FORMAT_B8G8R8A8_UNORM,
                    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                    DXGI_FORMAT_NV12,
                    colour,
                )
                .step("the card's converter asked for its colour")?;
            if !can.as_bool() {
                return Err("the card does not convert to the colour asked for".to_string());
            }
            let processor = device
                .CreateVideoProcessor(&ways, 0)
                .step("the card's converter made")?;

            context.VideoProcessorSetStreamColorSpace1(
                &processor,
                0,
                DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
            );
            context.VideoProcessorSetOutputColorSpace1(&processor, colour);
            context.VideoProcessorSetStreamAutoProcessingMode(&processor, 0, false);
            context.VideoProcessorSetStreamFrameFormat(
                &processor,
                0,
                D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            );
            // The part of the area that goes into the file, onto the whole of the file's
            // picture: pixel for pixel where the two are one size.
            let whole = |(width, height): (u32, u32)| RECT {
                left: 0,
                top: 0,
                right: width as i32,
                bottom: height as i32,
            };
            let (from, to) = (
                whole(kept(width, height)),
                whole((shape.width, shape.height)),
            );
            context.VideoProcessorSetStreamSourceRect(&processor, 0, true, Some(&from));
            context.VideoProcessorSetStreamDestRect(&processor, 0, true, Some(&to));
            context.VideoProcessorSetOutputTargetRect(&processor, true, Some(&to));

            let mut raw = std::ptr::null_mut();
            MFCreateVideoSampleAllocatorEx(&IMFVideoSampleAllocatorEx::IID, &mut raw)
                .step("the pool of textures made")?;
            let textures = IMFVideoSampleAllocatorEx::from_raw(raw);
            textures
                .SetDirectXManager(&card.manager)
                .step("the pool given the card")?;
            let how = attributes(3)?;
            how.SetUINT32(&MF_SA_D3D11_BINDFLAGS, D3D11_BIND_RENDER_TARGET.0 as u32)
                .step("the pool's textures described")?;
            how.SetUINT32(&MF_SA_D3D11_USAGE, D3D11_USAGE_DEFAULT.0 as u32)
                .step("the pool's textures described")?;
            how.SetUINT32(&MF_SA_BUFFERS_PER_SAMPLE, 1)
                .step("the pool's textures described")?;
            textures
                .InitializeSampleAllocatorEx(4, 16, &how, &picture_kind(shape)?)
                .step("the pool filled")?;
            Ok(Converter {
                card_device: card.device.clone(),
                card_context: card.context.clone(),
                shape,
                shrinker,
                device,
                context,
                ways,
                processor,
                textures,
                way_back: OnceCell::new(),
                _media: PhantomData,
            })
        }
    }

    /// The picture as a sample the encoder takes, for frame `n` of the file.
    pub fn convert(&self, picture: &ID3D11Texture2D, n: u32) -> Result<IMFSample, String> {
        let picture = match &self.shrinker {
            Some(shrinker) => shrinker.shrink(picture)?,
            None => picture,
        };
        let sample = self.texture()?;
        unsafe {
            let buffer = sample.GetBufferByIndex(0).step("the pool's texture")?;
            let on_card: IMFDXGIBuffer = buffer.cast().step("the pool's texture on the card")?;
            let mut raw = std::ptr::null_mut();
            on_card
                .GetResource(&ID3D11Texture2D::IID, &mut raw)
                .step("the pool's texture on the card")?;
            let into = ID3D11Texture2D::from_raw(raw);
            // The pool may give a slice of one large texture instead of a texture of its own.
            let slice = on_card.GetSubresourceIndex().step("the texture's slice")?;

            let mut input = None;
            self.device
                .CreateVideoProcessorInputView(
                    picture,
                    &self.ways,
                    &D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                        FourCC: 0,
                        ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                        Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                            Texture2D: D3D11_TEX2D_VPIV {
                                MipSlice: 0,
                                ArraySlice: 0,
                            },
                        },
                    },
                    Some(&mut input),
                )
                .step("the picture handed to the converter")?;
            let mut output = None;
            self.device
                .CreateVideoProcessorOutputView(
                    &into,
                    &self.ways,
                    &D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                        ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2DARRAY,
                        Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                            Texture2DArray: D3D11_TEX2D_ARRAY_VPOV {
                                MipSlice: 0,
                                FirstArraySlice: slice,
                                ArraySize: 1,
                            },
                        },
                    },
                    Some(&mut output),
                )
                .step("the converter given its texture")?;
            let output = output.ok_or("the card gave no way into the texture")?;

            let mut stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                pInputSurface: std::mem::ManuallyDrop::new(input),
                ..Default::default()
            };
            let done = self.context.VideoProcessorBlt(
                &self.processor,
                &output,
                0,
                std::slice::from_ref(&stream),
            );
            std::mem::ManuallyDrop::drop(&mut stream.pInputSurface);
            done.step("the picture converted")?;
            // Sent to the card before the encoder is told of it: Chromium's encoder notes that
            // NVIDIA's may otherwise read the texture before the picture is in it.
            self.card_context.Flush();

            buffer
                .GetMaxLength()
                .and_then(|length| buffer.SetCurrentLength(length))
                .step("the texture's length")?;
        }
        self.shape.stamp(&sample, n)?;
        Ok(sample)
    }

    /// A picture already converted, once more, for frame `n`: a new sample around the very same
    /// texture, for a screen that stands still.
    ///
    /// It keeps the first sample alive. The pool takes a texture back when that one is let go,
    /// and has the next picture drawn into it, whoever else is still reading. `first` is always
    /// what `convert` made and never itself a repeat: each holding the one before, an hour of a
    /// still screen would be a chain of a hundred thousand.
    pub fn again(&self, first: &IMFSample, n: u32) -> Result<IMFSample, String> {
        let repeat = unsafe {
            let repeat = MFCreateSample().step("a repeated picture")?;
            first
                .GetBufferByIndex(0)
                .and_then(|texture| repeat.AddBuffer(&texture))
                .and_then(|()| repeat.SetUnknown(&REPEATED, first))
                .step("a repeated picture")?;
            repeat
        };
        self.shape.stamp(&repeat, n)?;
        Ok(repeat)
    }

    /// A converted picture read back from the card, as the encoder is about to get it: for the
    /// software encoder, which takes its pictures from memory, and for the gates, which tell
    /// the card's conversion from the encoder's loss by it.
    pub fn peek(&self, sample: &IMFSample) -> Result<Nv12, String> {
        let Shape { width, height, .. } = self.shape;
        unsafe {
            let on_card: IMFDXGIBuffer = sample
                .GetBufferByIndex(0)
                .and_then(|buffer| buffer.cast())
                .step("the converted picture on the card")?;
            let mut raw = std::ptr::null_mut();
            on_card
                .GetResource(&ID3D11Texture2D::IID, &mut raw)
                .step("the converted picture on the card")?;
            let texture = ID3D11Texture2D::from_raw(raw);
            let slice = on_card.GetSubresourceIndex().step("the texture's slice")?;
            let staging = self.way_back(width, height)?;
            self.card_context
                .CopySubresourceRegion(staging, 0, 0, 0, 0, &texture, slice, None);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.card_context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .step("the converted picture read back")?;
            // Brightness first, then the colour differences at half the height, every row as
            // far from the last as the card says.
            let (wide, rows) = (width as usize, height as usize + height as usize / 2);
            let mut bytes = vec![0u8; wide * rows];
            for (n, row) in bytes.chunks_exact_mut(wide).enumerate() {
                std::ptr::copy_nonoverlapping(
                    (mapped.pData as *const u8).add(n * mapped.RowPitch as usize),
                    row.as_mut_ptr(),
                    wide,
                );
            }
            self.card_context.Unmap(staging, 0);
            Nv12::new(width, height, wide, height as usize, bytes)
                .ok_or_else(|| "the converted picture is not laid out as expected".to_string())
        }
    }

    fn way_back(&self, width: u32, height: u32) -> Result<&ID3D11Texture2D, String> {
        if let Some(made) = self.way_back.get() {
            return Ok(made);
        }
        let mut made = None;
        unsafe {
            self.card_device.CreateTexture2D(
                &D3D11_TEXTURE2D_DESC {
                    Width: width,
                    Height: height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_NV12,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                },
                None,
                Some(&mut made),
            )
        }
        .step("a texture to read the converted picture back")?;
        let made = made.ok_or("the card gave no texture")?;
        Ok(self.way_back.get_or_init(|| made))
    }

    /// Waits while the encoder still holds every texture there is.
    fn texture(&self) -> Result<IMFSample, String> {
        let since = Instant::now();
        loop {
            match unsafe { self.textures.AllocateSample() } {
                Err(err) if err.code() == MF_E_SAMPLEALLOCATOR_EMPTY => {
                    if since.elapsed() > PATIENCE {
                        return Err(format!(
                            "the encoder held every texture for {} seconds",
                            PATIENCE.as_secs()
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                other => return other.step("a texture from the pool"),
            }
        }
    }
}

/// How the file is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Container {
    /// Its index is written once, when it is closed.
    Ordinary,
    /// In pieces that each carry their own index: the working file of the plan's 3.6.
    Fragmented,
    /// The same, written by a sink Recon makes itself, over a file Recon opens itself, with
    /// the writer put around it. The file can then be opened a second time, which is what it
    /// takes to have Windows put it on the disk while it is written, and the sink can be told
    /// how long a fragment is at the least, in ten-millionths of a second (S5.4).
    Direct { fragment: Option<u64> },
}

/// Which encoder compresses the pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Encoder {
    /// The card's own where it has one for the size, and whatever Windows picks otherwise.
    Card,
    /// Windows' own, in software, fed from memory: the way out where a card's encoder
    /// refuses a size or writes a wrong picture.
    Software,
}

impl Encoder {
    /// Windows' own for a small picture. NVIDIA's refuses one narrower than 146 pixels, and
    /// what Windows then picks by itself fails on the first picture (S5.1); other cards have
    /// floors of their own, so the line is drawn well above. A picture this small costs the
    /// processor next to nothing.
    pub fn of(shape: Shape) -> Encoder {
        if shape.width.min(shape.height) < 256 {
            Encoder::Software
        } else {
            Encoder::Card
        }
    }
}

/// A file being written: one track of pictures and one of sound.
pub struct Writer<'m> {
    writer: IMFSinkWriter,
    shape: Shape,
    pictures: u32,
    sound: u32,
    /// The sink Recon made itself and the file under it, which are Recon's to close.
    own: Option<(IMFMediaSink, IMFByteStream)>,
    _media: PhantomData<&'m Media>,
}

impl<'m> Writer<'m> {
    pub fn create(
        card: &Card<'m>,
        file: &Path,
        shape: Shape,
        container: Container,
        steps: Steps,
        encoder: Encoder,
    ) -> Result<Self, String> {
        unsafe {
            let how = attributes(4)?;
            if encoder == Encoder::Card {
                how.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)
                    .step("the writer told of the card's encoder")?;
                how.SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, &card.manager)
                    .step("the writer given the card")?;
            } else {
                how.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 0)
                    .step("the writer told to leave the card's encoder")?;
            }
            how.SetUINT32(&MF_LOW_LATENCY, 0)
                .step("the writer told to take its time")?;
            let name = HSTRING::from(file);
            let opened = format!("{} opened for writing", file.display());
            let mut own = None;
            let (writer, tracks) = match container {
                Container::Direct { fragment } => {
                    // Windows' own file for a writer cannot be opened a second time for writing,
                    // whatever it is told (measured on 2026-12-28). The shell's can.
                    let shared = SHCreateStreamOnFileEx(
                        PCWSTR(name.as_ptr()),
                        (STGM_CREATE | STGM_READWRITE | STGM_SHARE_DENY_NONE).0,
                        // An ordinary file.
                        0x80,
                        true,
                        None,
                    )
                    .step(&opened)?;
                    let bytes = MFCreateMFByteStreamOnStream(&shared)
                        .step("the file handed to Windows' media parts")?;
                    let sink = MFCreateFMPEG4MediaSink(
                        &bytes,
                        &encoded_kind(shape)?,
                        &encoded_sound_kind()?,
                    )
                    .step("the sink made")?;
                    if let Some(fragment) = fragment {
                        sink.cast::<IMFAttributes>()
                            .and_then(|its| {
                                its.SetUINT64(&MF_MPEG4SINK_MIN_FRAGMENT_DURATION, fragment)
                            })
                            .step("the sink told how long a fragment is")?;
                    }
                    let writer = MFCreateSinkWriterFromMediaSink(&sink, &how)
                        .step("the writer put around the sink")?;
                    own = Some((sink, bytes));
                    // The sink's own two, in the order it was given them.
                    (writer, Some((0, 1)))
                }
                _ => {
                    how.SetGUID(
                        &MF_TRANSCODE_CONTAINERTYPE,
                        &if container == Container::Ordinary {
                            MFTranscodeContainerType_MPEG4
                        } else {
                            MFTranscodeContainerType_FMPEG4
                        },
                    )
                    .step("the writer told the file's kind")?;
                    let writer = MFCreateSinkWriterFromURL(PCWSTR(name.as_ptr()), None, &how)
                        .step(&opened)?;
                    (writer, None)
                }
            };
            let pictures = match tracks {
                Some((pictures, _)) => pictures,
                None => writer
                    .AddStream(&encoded_kind(shape)?)
                    .step("the pictures' track")?,
            };
            writer
                .SetInputMediaType(
                    pictures,
                    &picture_kind(shape)?,
                    &encoder_settings(steps, shape.rate, encoder)?,
                )
                .step("an encoder found for the pictures")?;
            let sound = match tracks {
                Some((_, sound)) => sound,
                None => writer
                    .AddStream(&encoded_sound_kind()?)
                    .step("the sound's track")?,
            };
            writer
                .SetInputMediaType(sound, &sound_kind()?, None)
                .step("an encoder found for the sound")?;
            writer.BeginWriting().step("the writing begun")?;
            Ok(Writer {
                writer,
                shape,
                pictures,
                sound,
                own,
                _media: PhantomData,
            })
        }
    }

    pub fn picture(&self, sample: &IMFSample) -> Result<(), String> {
        unsafe { self.writer.WriteSample(self.pictures, sample) }.step("a picture written")
    }

    /// A picture from memory, for the software encoder, which takes none from the card.
    pub fn picture_from_memory(&self, held: &Nv12, n: u32) -> Result<(), String> {
        let bytes = held
            .unpadded()
            .ok_or("a picture from memory has to be unpadded")?;
        self.picture_bytes(bytes, n)
    }

    /// A picture's own bytes from memory, brightness then colour with nothing between the
    /// rows, as picture `n` of the file. The card's encoder takes one so too (the exact cut,
    /// S5.13, proved by `--video-trim`).
    pub fn picture_bytes(&self, bytes: &[u8], n: u32) -> Result<(), String> {
        let whole = self.shape.width as usize
            * (self.shape.height as usize + self.shape.height.div_ceil(2) as usize);
        if bytes.len() < whole {
            return Err(format!(
                "a picture of {} bytes is not one of {}x{}",
                bytes.len(),
                self.shape.width,
                self.shape.height
            ));
        }
        let bytes = &bytes[..whole];
        unsafe {
            let buffer = MFCreateMemoryBuffer(bytes.len() as u32).step("room for a picture")?;
            let mut into = std::ptr::null_mut();
            buffer
                .Lock(&mut into, None, None)
                .step("room for a picture")?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), into, bytes.len());
            buffer.Unlock().step("room for a picture")?;
            buffer
                .SetCurrentLength(bytes.len() as u32)
                .step("the picture's length")?;
            let sample = MFCreateSample().step("a picture from memory")?;
            sample.AddBuffer(&buffer).step("a picture from memory")?;
            self.shape.stamp(&sample, n)?;
            self.picture(&sample)
        }
    }

    /// Sound from sample `start` of the recording on: 48 kHz, 16 bits, left and right.
    pub fn sound(&self, start: u64, pcm: &[i16]) -> Result<(), String> {
        if pcm.is_empty() {
            return Ok(());
        }
        let rate = i64::from(RATE);
        let count = pcm.len() as i64 / CHANNELS as i64;
        let time = |at: i64| at * SECOND / rate;
        let start = start as i64;
        unsafe {
            let bytes = std::mem::size_of_val(pcm);
            let buffer = MFCreateMemoryBuffer(bytes as u32).step("room for the sound")?;
            let mut into = std::ptr::null_mut();
            buffer
                .Lock(&mut into, None, None)
                .step("room for the sound")?;
            std::ptr::copy_nonoverlapping(pcm.as_ptr().cast::<u8>(), into, bytes);
            buffer.Unlock().step("room for the sound")?;
            buffer
                .SetCurrentLength(bytes as u32)
                .step("the sound's length")?;
            let sample = MFCreateSample().step("a piece of sound")?;
            sample.AddBuffer(&buffer).step("a piece of sound")?;
            sample.SetSampleTime(time(start)).step("the sound's time")?;
            // Never zero: the AAC encoder divides by it (the plan's 3.5).
            sample
                .SetSampleDuration(time(start + count) - time(start))
                .step("the sound's length in time")?;
            self.writer
                .WriteSample(self.sound, &sample)
                .step("a piece of sound written")
        }
    }

    /// The transforms Windows put on the pictures' way, by name: the encoder among them.
    pub fn transforms(&self) -> Vec<String> {
        let Ok(writer) = self.writer.cast::<IMFSinkWriterEx>() else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for n in 0.. {
            let mut kind = GUID::zeroed();
            let mut transform = None;
            if unsafe {
                writer.GetTransformForStream(self.pictures, n, Some(&mut kind), &mut transform)
            }
            .is_err()
            {
                break;
            }
            let name = transform
                .and_then(|t| unsafe { t.GetAttributes() }.ok())
                .and_then(|a| text(&a, &MFT_FRIENDLY_NAME_Attribute))
                .unwrap_or_else(|| "a transform with no name".to_string());
            found.push(if kind == MFT_CATEGORY_VIDEO_ENCODER {
                format!("{name} (the encoder)")
            } else {
                name
            });
        }
        found
    }

    /// What the encoder says its settings are, after it was told. What is in the file is
    /// another question, and `boxes.rs` answers that one.
    pub fn settings(&self) -> Vec<(&'static str, String)> {
        let mut raw = std::ptr::null_mut();
        let asked = unsafe {
            self.writer.GetServiceForStream(
                self.pictures,
                &GUID::zeroed(),
                &ICodecAPI::IID,
                &mut raw,
            )
        };
        if let Err(err) = asked {
            return vec![("the encoder's settings", format!("not to be read: {err}"))];
        }
        let codec = unsafe { ICodecAPI::from_raw(raw) };
        [
            ("rate control", CODECAPI_AVEncCommonRateControlMode),
            ("steps", CODECAPI_AVEncVideoEncodeFrameTypeQP),
            ("key frame every", CODECAPI_AVEncMPVGOPSize),
            ("B-frames", CODECAPI_AVEncMPVDefaultBPictureCount),
            ("CABAC", CODECAPI_AVEncH264CABACEnable),
            ("low latency", CODECAPI_AVLowLatencyMode),
            ("unhurried", CODECAPI_AVEncCommonQualityVsSpeed),
        ]
        .into_iter()
        .map(|(name, setting)| {
            (
                name,
                match unsafe { codec.GetValue(&setting) }.map(|value| plain(&value)) {
                    Ok(value) => match value.parse() {
                        Ok(packed) if name == "steps" => Steps::unpacked(packed).to_string(),
                        _ => value,
                    },
                    Err(err) => format!("not said ({err})"),
                },
            )
        })
        .collect()
    }

    /// Closes the file. Until this returns, an ordinary file cannot be played.
    ///
    /// A sink Recon made itself is Recon's to shut down, once the writer is let go, and the
    /// file under it Recon's to close: the writer does neither (Microsoft's page on
    /// `MFCreateSinkWriterFromMediaSink`). Left undone, the file's last few thousand bytes
    /// never reached it (measured on 2026-12-28).
    ///
    /// Whatever fails on the way, the sink is shut down and the file let go all the same, and
    /// the first failure is what comes back: a recording that ends on a failure leaves its
    /// working file for the next start to recover, which a file still held could not be
    /// (S5.7).
    pub fn finish(self) -> Result<(), String> {
        self.close(Closing::Whole)
    }

    /// Lets the file go with nothing more written to it: a recording made ready and never
    /// begun.
    pub fn abandon(self) {
        let _ = self.close(Closing::Refused);
    }

    pub(super) fn close(self, how: Closing) -> Result<(), String> {
        let Writer { writer, own, .. } = self;
        let closed = match how {
            Closing::Whole => unsafe { writer.Finalize() }.step("the file closed"),
            _ => Err("the file closed: the writer was not asked to".to_string()),
        };
        if how == Closing::AtOnce {
            return closed;
        }
        drop(writer);
        let mut first = closed.err();
        if let Some((sink, bytes)) = own {
            for (done, what) in unsafe {
                [
                    (bytes.Flush(), "the file's last bytes written"),
                    (sink.Shutdown(), "the sink shut down"),
                    (bytes.Close(), "the file let go"),
                ]
            } {
                if let Err(why) = done.step(what) {
                    first.get_or_insert(why);
                }
            }
        }
        first.map_or(Ok(()), Err)
    }

    /// How far the writer is behind what it was handed: pictures taken and not yet in the
    /// file, and bytes waiting to be written. It grows before memory does when the disk
    /// cannot keep up (the plan's 3.4).
    pub fn behind(&self) -> Option<(u64, u32)> {
        let mut said = MF_SINK_WRITER_STATISTICS {
            cb: std::mem::size_of::<MF_SINK_WRITER_STATISTICS>() as u32,
            ..Default::default()
        };
        unsafe { self.writer.GetStatistics(self.pictures, &mut said) }.ok()?;
        Some((
            said.qwNumSamplesReceived
                .saturating_sub(said.qwNumSamplesProcessed),
            said.dwByteCountQueued,
        ))
    }
}

/// How a file is closed. All but the first are for a check that puts a failure in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Closing {
    /// As a recording's is.
    Whole,
    /// The writer stands in for one that refuses to close, a dead encoder's way; the sink is
    /// shut down and the file let go.
    Refused,
    /// The same refusal with nothing done after it, as this was before S5.7.
    AtOnce,
}

pub(super) fn attributes(room: u32) -> Result<IMFAttributes, String> {
    let mut made = None;
    unsafe { MFCreateAttributes(&mut made, room) }.step("a list of attributes")?;
    made.ok_or_else(|| "Windows gave no list of attributes".to_string())
}

/// Two numbers packed as one, the way sizes and rates are written into a media type.
fn pair(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

/// What both video types say: the size, the rate, square pixels, and the colours, stated on
/// both sides so nothing between them has to guess.
unsafe fn video_kind(format: &GUID, shape: Shape) -> Result<IMFMediaType, String> {
    let kind = MFCreateMediaType().step("a video type")?;
    let say = || -> windows::core::Result<()> {
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        kind.SetGUID(&MF_MT_SUBTYPE, format)?;
        kind.SetUINT64(&MF_MT_FRAME_SIZE, pair(shape.width, shape.height))?;
        kind.SetUINT64(&MF_MT_FRAME_RATE, pair(shape.rate, 1))?;
        kind.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
        kind.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        kind.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32)?;
        kind.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32)?;
        kind.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32)?;
        kind.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32)
    };
    say().step("a video type described")?;
    Ok(kind)
}

/// What goes into the encoder.
unsafe fn picture_kind(shape: Shape) -> Result<IMFMediaType, String> {
    video_kind(&MFVideoFormat_NV12, shape)
}

/// What comes out of it.
unsafe fn encoded_kind(shape: Shape) -> Result<IMFMediaType, String> {
    let kind = video_kind(&MFVideoFormat_H264, shape)?;
    kind.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)
        .step("the profile")?;
    // Past 2160 rows NVIDIA's encoder calls any picture level 5.2, however narrow, and a player
    // may refuse that (measured on 2026-12-27). `Shape` asks nobody for more than 5.1.
    if shape.height > 2160 {
        kind.SetUINT32(&MF_MT_MPEG2_LEVEL, eAVEncH264VLevel5_1.0 as u32)
            .step("the level")?;
    }
    // Windows wants an average even where the rate follows the steps: a tenth of a bit for each
    // pixel, which the steps then override.
    let average = (u64::from(shape.width) * u64::from(shape.height) * u64::from(shape.rate) / 10)
        .clamp(500_000, 60_000_000) as u32;
    kind.SetUINT32(&MF_MT_AVG_BITRATE, average)
        .step("the average rate")?;
    Ok(kind)
}

/// The settings that have to reach the encoder with its input's type, before it settles on
/// what it will write (the plan's 3.3).
unsafe fn encoder_settings(
    steps: Steps,
    rate: u32,
    encoder: Encoder,
) -> Result<IMFAttributes, String> {
    let settings = attributes(7)?;
    // Windows' own keeps its own pace: it is there for a processor that has the work to itself.
    if encoder == Encoder::Card {
        settings
            .SetUINT32(&CODECAPI_AVEncCommonQualityVsSpeed, UNHURRIED)
            .step("the encoder's settings")?;
    }
    // Microsoft lists it among what a certified encoder has to take, and says that one with a
    // single step for every picture takes `AVEncVideoEncodeQP` in its place.
    settings
        .SetUINT64(&CODECAPI_AVEncVideoEncodeFrameTypeQP, steps.packed())
        .step("the encoder's steps")?;
    for (setting, value) in [
        (
            CODECAPI_AVEncCommonRateControlMode,
            eAVEncCommonRateControlMode_Quality.0 as u32,
        ),
        (CODECAPI_AVEncMPVGOPSize, KEY_FRAME_EVERY * rate),
        (CODECAPI_AVEncMPVDefaultBPictureCount, 0),
        (CODECAPI_AVEncH264CABACEnable, 1),
        (CODECAPI_AVLowLatencyMode, 0),
    ] {
        settings
            .SetUINT32(&setting, value)
            .step("the encoder's settings")?;
    }
    Ok(settings)
}

unsafe fn audio_kind(format: &GUID) -> Result<IMFMediaType, String> {
    let kind = MFCreateMediaType().step("a sound type")?;
    let say = || -> windows::core::Result<()> {
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        kind.SetGUID(&MF_MT_SUBTYPE, format)?;
        kind.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
        kind.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, CHANNELS as u32)?;
        kind.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)
    };
    say().step("a sound type described")?;
    Ok(kind)
}

unsafe fn sound_kind() -> Result<IMFMediaType, String> {
    let kind = audio_kind(&MFAudioFormat_PCM)?;
    let block = 2 * CHANNELS as u32;
    kind.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, block)
        .step("the sound's block")?;
    kind.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, block * RATE)
        .step("the sound's rate")?;
    Ok(kind)
}

unsafe fn encoded_sound_kind() -> Result<IMFMediaType, String> {
    let kind = audio_kind(&MFAudioFormat_AAC)?;
    kind.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, SOUND_BITS / 8)
        .step("the sound's rate")?;
    Ok(kind)
}

/// A piece of text out of a list of attributes.
pub fn text(from: &IMFAttributes, key: &GUID) -> Option<String> {
    let mut raw = PWSTR::null();
    let mut length = 0;
    unsafe {
        from.GetAllocatedString(key, &mut raw, &mut length).ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        text
    }
}

/// A setting's value in figures. Only the kinds the encoder's settings come in.
fn plain(value: &VARIANT) -> String {
    unsafe {
        let inner = &value.Anonymous.Anonymous;
        match inner.vt {
            VT_UI4 => inner.Anonymous.ulVal.to_string(),
            VT_UI8 => inner.Anonymous.ullVal.to_string(),
            VT_BOOL => if inner.Anonymous.boolVal.as_bool() {
                "on"
            } else {
                "off"
            }
            .to_string(),
            other => format!("of a kind not read here, {}", other.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_of_frames_is_one_second_to_the_last_ten_millionth_two_hours_in() {
        for shape in [Shape::of(1920, 1080), Shape::of(4096, 2304)] {
            let rate = shape.rate;
            assert_eq!(shape.time(0), 0);
            assert_eq!(shape.time(rate), SECOND);
            assert_eq!(shape.time(rate * 7_200), 7_200 * SECOND);
            for n in 0..90 {
                let long = shape.time(n + 1) - shape.time(n);
                let even = SECOND / i64::from(rate);
                assert!((even..=even + 1).contains(&long), "frame {n} lasts {long}");
            }
        }
    }

    #[test]
    fn the_steps_are_packed_key_frames_first_and_come_back_the_same() {
        assert_eq!(STEPS.key, 15, "the coarsest a key frame is left alone at");
        let steps = Steps {
            key: 15,
            between: 26,
        };
        assert_eq!(steps.packed(), 0x001a_001a_000f);
        assert_eq!(Steps::unpacked(steps.packed()), steps);
    }

    #[test]
    fn an_area_that_fits_is_kept_pixel_for_pixel_and_an_odd_one_loses_a_line() {
        let size = |width, height| {
            let shape = Shape::of(width, height);
            (shape.width, shape.height)
        };
        assert_eq!(size(1920, 1080), (1920, 1080));
        assert_eq!(size(1921, 1081), (1920, 1080));
        assert_eq!(size(65, 64), (64, 64));
        assert_eq!(size(4096, 1440), (4096, 1440));
        assert_eq!(size(4097, 1440), (4096, 1440));
    }

    #[test]
    fn an_area_that_does_not_fit_is_shrunk_alike_both_ways() {
        let size = |width, height| {
            let shape = Shape::of(width, height);
            (shape.width, shape.height)
        };
        // Rotem's whole screen, to four fifths.
        assert_eq!(size(5120, 1440), (4096, 1152));
        assert_eq!(size(5120, 2880), (4096, 2304));
        assert_eq!(size(7680, 4320), (4096, 2304));
        // One pixel too wide, and too tall for its width.
        assert_eq!(size(4098, 1000), (4096, 1000));
        assert_eq!(size(2160, 3840), (1296, 2304));
        for (width, height) in [(5121, 1441), (4500, 777), (9000, 65), (3000, 9001)] {
            let (across, down) = size(width, height);
            assert!(across <= MOST_ACROSS && down <= MOST_DOWN && across % 2 + down % 2 == 0);
            let off = f64::from(width) * f64::from(down) / f64::from(height) - f64::from(across);
            let one_row = f64::from(width) / f64::from(height);
            assert!(
                off.abs() <= 1.1 * one_row.max(1.0) + 1.0,
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn a_picture_past_level_five_one_gets_fewer_a_second() {
        assert_eq!(Shape::of(1920, 1080).rate, 30);
        assert_eq!(Shape::of(5120, 1440).rate, 30);
        assert_eq!(Shape::of(3840, 2160).rate, 30);
        assert_eq!(Shape::of(4096, 2304).rate, 26);
        assert_eq!(Shape::whole(2160, 3840).rate, 30);
        assert_eq!(Shape::of(64, 64).rate, 30);
    }
}
