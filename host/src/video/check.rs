//! The flags that run the video gates, and the evidence each one prints.

use windows::core::PWSTR;
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaType, MFAudioFormat_AAC, MFMediaType_Video, MFTEnumEx,
    MFT_FRIENDLY_NAME_Attribute, MFTranscodeGetAudioOutputAvailableTypes, MFVideoFormat_H264,
    MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER,
    MFT_ENUM_FLAG_SYNCMFT, MFT_REGISTER_TYPE_INFO, MF_MT_AUDIO_AVG_BYTES_PER_SECOND,
    MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND,
};
use windows::Win32::System::Com::CoTaskMemFree;

use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P601, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
};

use super::boxes::{Colour, Kind, Walk};
use super::colour::{from_file, to_file, Nv12};
use super::imports::{Imports, Library};
use super::judge::{apart, rgb, Found, Still, Tally, Truth};
use super::media::{Media, PARTS};
use super::path::{
    kept, Card, Container, Converter, Encoder, Shape, Steps, Writer, KEY_FRAME_EVERY, STEPS,
    UNHURRIED,
};
use super::reader::Reader;
use super::shrink::weighed;
use super::synthetic::{flashes, sound, sound_at, standing, Synthetic, CHANNELS, RATE, STANDS};
use crate::capture::screen::WholeVirtualScreen;
use crate::capture::CaptureSource;

/// Every function this program takes from the late libraries, each of them called by one of
/// the gate's runs: `--video-ground`, `--video-make`, with `--direct` for the sink Recon makes
/// itself, or `--video-read`.
///
/// The list is held against the program's own late list both ways. A function linked late and
/// not here is one no check calls: add its call to a check, then its name. A function here and
/// not in the late list is the linker's fault the plan names (windows-rs issue 5442): it left
/// the function out without a word, and the first call to it would end the program.
const CALLED: [&str; 15] = [
    "MFCreateAttributes",
    "MFCreateDXGIDeviceManager",
    "MFCreateFMPEG4MediaSink",
    "MFCreateMFByteStreamOnStream",
    "MFCreateMediaType",
    "MFCreateMemoryBuffer",
    "MFCreateSample",
    "MFCreateSinkWriterFromMediaSink",
    "MFCreateSinkWriterFromURL",
    "MFCreateSourceReaderFromURL",
    "MFCreateVideoSampleAllocatorEx",
    "MFShutdown",
    "MFStartup",
    "MFTEnumEx",
    "MFTranscodeGetAudioOutputAvailableTypes",
];

/// `--video-ground`: what this program asks Windows for and when, whether the media parts
/// start, and what they offer here. With `--media-missing` it looks for a library no Windows
/// has, which is what an N edition meets, and the still capture has to work all the same.
pub fn ground(media_missing: bool) -> i32 {
    let mut tally = Tally::default();
    match std::env::current_exe()
        .map_err(|err| err.to_string())
        .and_then(|program| Imports::of(&program))
    {
        Ok(imports) => {
            println!(
                "wanted at the start: {}",
                names(&imports.at_start).join(", ")
            );
            for library in &imports.late {
                println!(
                    "wanted late: {}: {}",
                    library.name,
                    library.functions.join(", ")
                );
            }
            for part in PARTS {
                tally.check(
                    !Imports::has(&imports.at_start, part) && Imports::has(&imports.late, part),
                    &format!("{part} is asked for late and not at the start"),
                );
            }
            let mut late: Vec<&str> = imports
                .late
                .iter()
                .flat_map(|library| library.functions.iter().map(String::as_str))
                .collect();
            late.sort_unstable();
            let mut called = CALLED.to_vec();
            called.sort_unstable();
            let differ: Vec<&str> = late
                .iter()
                .filter(|name| !called.contains(name))
                .chain(called.iter().filter(|name| !late.contains(name)))
                .copied()
                .collect();
            tally.check(
                differ.is_empty(),
                &format!(
                    "the late list holds the {} functions the checks call, no more and no fewer{}",
                    CALLED.len(),
                    if differ.is_empty() {
                        String::new()
                    } else {
                        format!(": {} differ", differ.join(", "))
                    }
                ),
            );
        }
        Err(err) => tally.check(false, &format!("this program's own imports read: {err}")),
    }

    if media_missing {
        let refused = Media::start_from(&["mfplat-of-no-windows.dll"]).err();
        println!(
            "said to the person: {}",
            refused
                .as_ref()
                .map(|why| why.to_string())
                .unwrap_or_default()
        );
        tally.check(
            refused.is_some_and(|why| why.to_string().contains("Media Feature Pack")),
            "a missing library is told as the Media Feature Pack",
        );
        match WholeVirtualScreen.freeze() {
            Ok(frame) => {
                let first = &frame.rgba[..4];
                tally.check(
                    frame.width() > 0 && frame.rgba.as_chunks::<4>().0.iter().any(|p| p != first),
                    &format!(
                        "the still capture works without it: {}x{} frozen, more than one colour in it",
                        frame.width(),
                        frame.height()
                    ),
                );
            }
            Err(err) => tally.check(false, &format!("the still capture works without it: {err}")),
        }
        return tally.code();
    }

    match Media::start() {
        Ok(_media) => {
            tally.check(true, "Windows' media parts were found and started");
            match unsafe { h264_encoders() } {
                Ok(encoders) => {
                    for (kind, name) in &encoders {
                        println!("H.264 encoder: {name}, {kind}");
                    }
                    tally.check(!encoders.is_empty(), "Windows offers an H.264 encoder");
                }
                Err(err) => tally.check(false, &format!("Windows offers an H.264 encoder: {err}")),
            }
            match unsafe { aac_at_48k_stereo() } {
                Ok(rates) => {
                    println!("AAC at 48 kHz stereo, kbit/s: {rates:?}");
                    tally.check(
                        rates.contains(&96),
                        "Windows offers AAC at 48 kHz stereo and 96 kbit/s",
                    );
                }
                Err(err) => tally.check(false, &format!("Windows offers AAC: {err}")),
            }
        }
        Err(why) => tally.check(
            false,
            &format!("Windows' media parts were found and started: {why}"),
        ),
    }
    tally.code()
}

fn names(libraries: &[Library]) -> Vec<&str> {
    libraries.iter().map(|lib| lib.name.as_str()).collect()
}

/// A fault put into a file on purpose, so the checks that read it are seen to notice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    None,
    /// Every picture one pixel to the left of where it belongs: a cut that is one pixel off.
    Shift,
    /// The card told to write BT.601 colour into a file that says it holds BT.709.
    Matrix,
    /// A large area shrunk by the card on its way, and not by Recon.
    Shrink,
}

/// What `--video-make` was asked for.
pub struct Wanted {
    pub file: std::path::PathBuf,
    /// The area's size, which the file's follows from (`Shape`).
    pub area: (u32, u32),
    pub seconds: u32,
    pub noisy: bool,
    /// The source counts for four seconds, stands still for eight and goes on, and a picture
    /// that is the one before is handed over as the same texture again.
    pub still: bool,
    pub container: Container,
    /// Fed by the clock, thirty a second, and not as fast as the card takes them.
    pub paced: bool,
    pub fault: Fault,
    pub steps: Steps,
    /// `None` for the one the size asks for (`Encoder::of`).
    pub encoder: Option<Encoder>,
}

/// A size as a command line has it, 1920x1080.
pub fn size(text: &str) -> Result<(u32, u32), String> {
    text.split_once('x')
        .and_then(|(width, height)| Some((width.parse().ok()?, height.parse().ok()?)))
        .ok_or_else(|| format!("a size is written 1920x1080, not {text}"))
}

impl Wanted {
    /// Three seconds of an area through the way a recording goes, with nothing asked for.
    pub(super) fn plain(file: std::path::PathBuf, area: (u32, u32)) -> Wanted {
        Wanted {
            file,
            area,
            seconds: 3,
            noisy: false,
            still: false,
            container: Container::Ordinary,
            paced: false,
            fault: Fault::None,
            steps: STEPS,
            encoder: None,
        }
    }

    fn shape(&self) -> Shape {
        Shape::of(self.area.0, self.area.1)
    }

    /// From the command line: `--video-make <file> --size 1920x1080 --seconds 10 --noise
    /// --still --fragmented --direct --fragment-seconds 1 --paced --software --steps 15-24
    /// --fault shift`,
    /// everything after the file optional.
    pub fn from(file: String, value: impl Fn(&str) -> Option<String>) -> Result<Wanted, String> {
        let area = size(&value("--size").unwrap_or_else(|| "1920x1080".to_string()))?;
        let seconds = match value("--seconds") {
            None => 10,
            Some(text) => text
                .parse()
                .map_err(|_| format!("a number of seconds is wanted, not {text}"))?,
        };
        let has = |flag: &str| std::env::args().any(|a| a == flag);
        Ok(Wanted {
            file: file.into(),
            area,
            seconds,
            noisy: has("--noise"),
            still: has("--still"),
            container: if has("--direct") {
                Container::Direct {
                    fragment: match value("--fragment-seconds") {
                        None => None,
                        Some(text) => Some(
                            text.parse::<f64>()
                                .map(|seconds| (seconds * 1e7) as u64)
                                .map_err(|_| {
                                    format!("a fragment's seconds are wanted, not {text}")
                                })?,
                        ),
                    },
                }
            } else if has("--fragmented") {
                Container::Fragmented
            } else {
                Container::Ordinary
            },
            paced: has("--paced"),
            encoder: has("--software").then_some(Encoder::Software),
            steps: value("--steps").map_or(Ok(STEPS), |text| text.parse())?,
            fault: match value("--fault").as_deref() {
                None => Fault::None,
                Some("shift") => Fault::Shift,
                Some("matrix") => Fault::Matrix,
                Some("shrink") => Fault::Shrink,
                Some(other) => {
                    return Err(format!("a fault is shift, matrix or shrink, not {other}"))
                }
            },
        })
    }
}

/// `--video-make`: a file of made pictures and made sound, through the way the product will use.
pub fn make(wanted: &Wanted) -> i32 {
    let mut tally = Tally::default();
    if let Err(err) = write(wanted, &mut tally) {
        tally.check(false, &err);
    }
    tally.code()
}

pub(super) fn write(wanted: &Wanted, tally: &mut Tally) -> Result<(), String> {
    let (width, height) = wanted.area;
    let shape = wanted.shape();
    let encoder = wanted.encoder.unwrap_or_else(|| Encoder::of(shape));
    let mut source = Synthetic::new(width, height, wanted.noisy)
        .ok_or("an area under 64 by 64 is not recorded")?;
    source.rate = shape.rate;
    let truth = Truth::of(wanted.area, (shape.width, shape.height))
        .ok_or("an area under 64 by 64 is not recorded")?;
    let media = Media::start().map_err(|why| why.to_string())?;
    let card = Card::open(&media)?;
    let picture = card.picture(width, height)?;
    let converter = match wanted.fault {
        Fault::Matrix => Converter::writing(
            &card,
            wanted.area,
            shape,
            None,
            DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P601,
        )?,
        Fault::Shrink => Converter::writing(
            &card,
            wanted.area,
            shape,
            None,
            DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
        )?,
        _ => Converter::new(&card, wanted.area, shape)?,
    };
    let writer = Writer::create(
        &card,
        &wanted.file,
        shape,
        wanted.container,
        wanted.steps,
        encoder,
    )?;
    println!("on the pictures' way: {}", writer.transforms().join(", "));
    settings(&writer.settings(), wanted.steps, shape.rate, encoder, tally);
    if wanted.fault != Fault::None {
        println!("a fault is put in on purpose: {:?}", wanted.fault);
    }

    let frames = wanted.seconds * shape.rate;
    // Whoever means to end this program in the middle counts from this line (S5.4).
    println!("feeding");
    let since = std::time::Instant::now();
    let mut painting = std::time::Duration::ZERO;
    let (mut latest, mut longest) = (0.0f64, 0.0f64);
    // The picture handed over last: its number, and the sample it went in.
    let mut last = None;
    let mut repeats = 0;
    let mut pcm = Vec::new();
    for n in 0..frames {
        if wanted.paced {
            let due = std::time::Duration::from_secs_f64(f64::from(n) / f64::from(shape.rate));
            if let Some(early) = due.checked_sub(since.elapsed()) {
                std::thread::sleep(early);
            }
            latest = latest.max((since.elapsed().as_secs_f64() - due.as_secs_f64()) * 1000.0);
        }
        let number = if wanted.still {
            standing(n, shape.rate)
        } else {
            n
        };
        let mut handing = std::time::Instant::now();
        let converted = match &last {
            Some((shown, first)) if *shown == number => {
                repeats += 1;
                converter.again(first, n)?
            }
            _ => {
                let bgra = source.frame(number);
                painting += handing.elapsed();
                if wanted.fault == Fault::Shift {
                    let mut shifted = bgra.to_vec();
                    shifted.rotate_left(4);
                    card.put(&shifted, width, height, &picture);
                } else {
                    card.put(bgra, width, height, &picture);
                }
                handing = std::time::Instant::now();
                let converted = converter.convert(&picture, n)?;
                last = Some((number, converted.clone()));
                converted
            }
        };
        if n == 0 {
            // The card's own conversion, before any encoder has touched the picture.
            let before = converter.peek(&converted)?;
            if kept(width, height) != (shape.width, shape.height) {
                shrunk(source.frame(number), wanted.area, &before, tally);
            }
            let worst = truth
                .corners()
                .iter()
                .chain(truth.patches())
                .map(|block| {
                    let (found, its) = (truth.inner(&before, block), to_file(rgb(block.bgr)));
                    (apart(found, its), block, found, its)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((far, block, found, its)) = worst {
                tally.check(
                    far <= 1.0,
                    &format!(
                        "the card converts to BT.709 at 16 to 235 as told, before any encoder: every flat colour within {far:.2} of its numbers; the furthest, {:?}, is {:.1}, {:.1}, {:.1} for {:.1}, {:.1}, {:.1}",
                        rgb(block.bgr), found.0, found.1, found.2, its.0, its.1, its.2
                    ),
                );
            }
        }
        match encoder {
            Encoder::Card => writer.picture(&converted)?,
            Encoder::Software => writer.picture_from_memory(&converter.peek(&converted)?, n)?,
        }
        longest = longest.max(handing.elapsed().as_secs_f64() * 1000.0);
        let (from, to) = (sound_at(n, shape.rate), sound_at(n + 1, shape.rate));
        pcm.resize((to - from) as usize * CHANNELS, 0);
        sound(from, &mut pcm);
        writer.sound(from, &pcm)?;
    }
    let fed = since.elapsed();
    writer.finish()?;
    // What the encoder still held when the last picture was handed over is its work too.
    let done = since.elapsed();
    let bytes = std::fs::metadata(&wanted.file)
        .map_err(|err| format!("the file's size: {err}"))?
        .len();
    println!(
        "written: {width}x{height} as {}x{}, {frames} frames at {} a second, {:.1} MB, {:.0} frames a second ({:.1} s, {:.1} s of it making the pictures, {:.2} s of it closing the file)",
        shape.width,
        shape.height,
        shape.rate,
        bytes as f64 / 1e6,
        f64::from(frames) / done.as_secs_f64(),
        done.as_secs_f64(),
        painting.as_secs_f64(),
        (done - fed).as_secs_f64(),
    );
    if wanted.still {
        println!("the encoder took the same texture again {repeats} times");
    }
    if wanted.paced {
        let a_second = f64::from(frames) / fed.as_secs_f64();
        tally.check(
            (a_second - f64::from(shape.rate)).abs() <= 1.0,
            &format!(
                "fed by the clock: {frames} pictures in {:.2} s, {a_second:.2} a second; the latest {latest:.1} ms after its tick; a picture took {longest:.1} ms at the most to convert and hand over",
                fed.as_secs_f64()
            ),
        );
    }
    Ok(())
}

/// A shrunk picture as the encoder is given it, against the formula worked out here from the
/// whole one: the brightness of every thirteenth pixel each way.
fn shrunk(whole: &[u8], (width, height): (u32, u32), before: &Nv12, tally: &mut Tally) {
    let file = (before.width, before.height);
    let (mut looked_at, mut furthest) = (0, 0.0f64);
    for y in (0..file.1).step_by(13) {
        for x in (0..file.0).step_by(13) {
            let [b, g, r] = [0, 1, 2].map(|colour| {
                weighed((x, y), kept(width, height), file, |x, y| {
                    f64::from(whole[(y as usize * width as usize + x as usize) * 4 + colour])
                })
                .round() as u8
            });
            furthest = furthest.max((f64::from(before.held(x, y).0) - to_file((r, g, b)).0).abs());
            looked_at += 1;
        }
    }
    tally.check(
        furthest <= 2.0,
        &format!(
            "the picture is shrunk as Recon's own formula says: the brightness of {looked_at} pixels is within {furthest:.2} of it"
        ),
    );
}

/// The encoder's settings, read back from it, against what it was told.
fn settings(
    said: &[(&'static str, String)],
    steps: Steps,
    rate: u32,
    encoder: Encoder,
    tally: &mut Tally,
) {
    let as_told = |name: &str, value: &str| match name {
        "rate control" => value == "3",
        "steps" => value == steps.to_string(),
        "key frame every" => value == (KEY_FRAME_EVERY * rate).to_string(),
        // NVIDIA's does not say, and the file is asked instead.
        "B-frames" => value == "0" || value.starts_with("not said"),
        "CABAC" => value == "on",
        "low latency" => value == "off",
        "unhurried" => encoder != Encoder::Card || value == UNHURRIED.to_string(),
        _ => false,
    };
    let all: Vec<String> = said
        .iter()
        .map(|(name, value)| format!("{name} {value}"))
        .collect();
    tally.check(
        said.iter().all(|(name, value)| as_told(name, value)),
        &format!("the encoder says it was set as told: {}", all.join(", ")),
    );
}

/// What a file says of itself, against what was asked of it.
fn facts(wanted: &Wanted, tally: &mut Tally) -> Result<(), String> {
    let shape = wanted.shape();
    let walk = Walk::of(&wanted.file)?;
    for line in walk
        .lines()
        .iter()
        .skip_while(|line| !line.starts_with("layout"))
    {
        println!("  {line}");
    }
    let track = walk.track(Kind::Pictures).ok_or("a track of pictures")?;
    let pictures = track.pictures.as_ref().ok_or("the pictures described")?;
    let stream = pictures.stream.as_ref().ok_or("the stream described")?;
    let size = (shape.width, shape.height);
    tally.check(
        (stream.width, stream.height) == size
            && (u32::from(pictures.width), u32::from(pictures.height)) == size
            && stream.profile == 100
            && stream.level <= 51,
        &format!(
            "the file is {}x{}, High, level {}, and 5.1 is the most a player is asked for",
            stream.width,
            stream.height,
            stream.level_name()
        ),
    );
    let lasts = track.samples.first().map_or(0, |sample| sample.lasts);
    tally.check(
        lasts > 0 && track.ticks == lasts * shape.rate,
        &format!(
            "the file runs at {} a second: {} ticks a second, {lasts} a picture",
            shape.rate, track.ticks
        ),
    );
    tally.check(
        pictures.order.both_ways == 0
            && pictures.order.unread == 0
            && track.seconds(track.widest_gap()) <= f64::from(KEY_FRAME_EVERY) + 0.001,
        &format!(
            "no B-frames, and a key frame every {:.3} s at the most",
            track.seconds(track.widest_gap())
        ),
    );
    let said = |colour: Colour| {
        (
            colour.primaries,
            colour.transfer,
            colour.matrix,
            colour.full_range,
        ) == (1, 1, 1, Some(false))
    };
    tally.check(
        pictures.container_colour.is_some_and(said) && stream.colour.is_none_or(said),
        "the file says its colours: BT.709, 16 to 235, and its stream says nothing else",
    );
    Ok(())
}

/// `--video-sizes`: every kind of size a recording can have, made, read from its own bytes,
/// decoded and judged, in one run.
pub fn sizes() -> i32 {
    let mut tally = Tally::default();
    let file = match std::env::current_exe() {
        Ok(program) => program.with_file_name("s53-sizes.mp4"),
        Err(err) => {
            tally.check(false, &format!("a place for the files: {err}"));
            return tally.code();
        }
    };
    let plain = |area| Wanted::plain(file.clone(), area);
    for (what, wanted) in [
        ("an odd size", plain((1921, 1081))),
        ("the smallest", plain((64, 64))),
        ("the last that goes through software", plain((254, 1000))),
        ("the first that goes to the card", plain((256, 256))),
        ("a full HD screen", plain((1920, 1080))),
        ("the widest kept pixel for pixel", plain((4096, 1152))),
        ("the whole of a 5120x1440 screen", plain((5120, 1440))),
        (
            "the same screen, and noise",
            Wanted {
                noisy: true,
                ..plain((5120, 1440))
            },
        ),
        (
            "the same screen's width, as low as an area gets",
            plain((5120, 64)),
        ),
        ("the largest, at its own rate", plain((4096, 2304))),
        ("a 4K screen on its side", plain((2160, 3840))),
        (
            "Windows' own encoder at 4096 across",
            Wanted {
                encoder: Some(Encoder::Software),
                ..plain((4096, 1152))
            },
        ),
        (
            "Windows' own encoder at 4096 across, and noise",
            Wanted {
                encoder: Some(Encoder::Software),
                noisy: true,
                ..plain((4096, 1152))
            },
        ),
    ] {
        println!("=== {what}: {}x{}", wanted.area.0, wanted.area.1);
        for done in [
            write(&wanted, &mut tally),
            facts(&wanted, &mut tally),
            hold(&wanted.file, Some(wanted.area), false, false, &mut tally),
        ] {
            if let Err(err) = done {
                tally.check(false, &err);
            }
        }
    }
    let _ = std::fs::remove_file(&file);
    tally.code()
}

/// `--video-boxes`: what is in a file, read from its own bytes.
pub fn boxes(file: &std::path::Path) -> i32 {
    match Walk::of(file) {
        Ok(walk) => {
            for line in walk.lines() {
                println!("{line}");
            }
            0
        }
        Err(err) => {
            println!("FAIL {err}");
            1
        }
    }
}

/// `--video-read`: a file `--video-make` wrote, held against what was put into it: every
/// picture's own number and time, its edges and colours, the square's flash, and the click's
/// place in the sound. `area` is the size it was made from, where that is not the file's own,
/// and `still` says the source stood still for a while.
pub fn read(file: &std::path::Path, area: Option<(u32, u32)>, still: bool) -> i32 {
    let mut tally = Tally::default();
    if let Err(err) = hold(file, area, still, false, &mut tally) {
        tally.check(false, &err);
    }
    tally.code()
}

/// `recovered` is for a file whose end a crash chose: its sound may stop a little before its
/// pictures or after them, so the last flash may have no click, or the last click no flash.
pub(super) fn hold(
    file: &std::path::Path,
    area: Option<(u32, u32)>,
    still: bool,
    recovered: bool,
    tally: &mut Tally,
) -> Result<(), String> {
    let walk = Walk::of(file)?;
    let track = walk
        .track(Kind::Pictures)
        .ok_or("the file has a track of pictures")?;
    let listed = track.samples.len();
    tally.check(
        walk.tracks
            .iter()
            .all(|track| !track.edited && track.samples.first().is_some_and(|s| s.time == 0)),
        "every track starts at zero, and none is shifted by an edit list",
    );
    let lasts = track
        .samples
        .first()
        .map_or(1, |sample| sample.lasts.max(1));
    let rate = (track.ticks / lasts).max(1);
    // One tick of the file's own clock, a thousandth of a picture: on a file in fragments
    // Windows hands every time back that much early from the third fragment on, though the
    // file's own figures are right (2026-12-26).
    let tick = (10_000_000 / i64::from(track.ticks.max(1))) + 1;
    let media = Media::start().map_err(|why| why.to_string())?;
    let reader = Reader::open(&media, file)?;
    let mut truth = None;
    let (mut count, mut wrong_number, mut wrong_time, mut wrong_flash) = (0u32, 0, 0, 0);
    let mut first_wrong = None;
    let mut found = Found::default();
    let mut stretch = Still::default();
    let mut stretch_bytes = 0u64;
    while let Some(picture) = reader.picture()? {
        let held = picture.held;
        let truth = match &truth {
            Some(truth) => truth,
            None => {
                let size = (held.width, held.height);
                let made = Truth::of(area.unwrap_or(size), size)
                    .ok_or("the picture is too small to hold a number")?;
                // The first picture's patches, each held against its numbers, for whoever
                // reads the run: what the file holds, what it should, and the colour it makes.
                for patch in made.patches() {
                    let (found, its) = (made.inner(&held, patch), to_file(rgb(patch.bgr)));
                    let colour = from_file(found);
                    println!(
                        "  {:>15}: the file holds {:5.1} {:5.1} {:5.1} for {:5.1} {:5.1} {:5.1}, which reads {:5.1} {:5.1} {:5.1}",
                        format!("{:?}", rgb(patch.bgr)), found.0, found.1, found.2, its.0, its.1, its.2, colour.0, colour.1, colour.2
                    );
                }
                truth.insert(made)
            }
        };
        let shown = if still { standing(count, rate) } else { count };
        let number = truth.number(&held);
        if number != Some(shown) {
            wrong_number += 1;
            first_wrong.get_or_insert((count, number, shown));
        }
        let time = i64::from(count) * 10_000_000 / i64::from(rate);
        wrong_time += u32::from((picture.time - time).abs() > tick);
        wrong_flash += u32::from(truth.flash(&held) != flashes(shown, rate));
        // Edges and colours, on two pictures of every second.
        if count.is_multiple_of(rate / 2) {
            found.look(truth, &held);
        }
        if still && count > 0 && standing(count - 1, rate) == shown {
            stretch_bytes += track
                .samples
                .get(count as usize)
                .map_or(0, |sample| u64::from(sample.length));
            let key = track.samples.get(count as usize).is_some_and(|s| s.key);
            stretch.add(held, key);
        }
        count += 1;
    }
    tally.check(
        count as usize == listed && count > 0,
        &format!("every picture the index lists decodes: {count} of {listed}"),
    );
    tally.check(
        wrong_number == 0,
        &match first_wrong {
            None => "every picture says its own number".to_string(),
            Some((at, number, shown)) => {
                format!("every picture says its own number: {wrong_number} do not, the first at {at}, which says {number:?} for {shown}")
            }
        },
    );
    tally.check(
        wrong_time == 0,
        &format!("every picture is at its own place, {rate} a second: {wrong_time} are not"),
    );
    tally.check(
        wrong_flash == 0,
        &format!("the square is white in the first tenth of every second and only then: {wrong_flash} pictures disagree"),
    );
    found.say(tally);
    if still {
        stretch.say(STANDS * rate, tally);
        println!(
            "a repeated picture takes {:.0} bytes of the file",
            stretch_bytes as f64 / f64::from(stretch.count.max(1))
        );
    }

    let (begins, left) = reader.sound()?;
    // Where each click begins, against the whole second it belongs to. A quarter of the way up
    // is past what the encoder smears ahead of it.
    let mut heard = Vec::new();
    let mut at = 0;
    while let Some(found) = left[at..].iter().position(|s| s.unsigned_abs() > 8_000) {
        let place = (at + found) as i64 + begins * i64::from(RATE) / 10_000_000;
        let second = (place + i64::from(RATE) / 2) / i64::from(RATE);
        heard.push((second, place - second * i64::from(RATE)));
        at = (at + found + RATE as usize / 2).min(left.len());
    }
    // The first ten milliseconds of a file do not survive the encoding (measured on 2026-12-26
    // with a steady tone: the first 512 samples come back silent, the rest whole), and the
    // first click is no longer than that. So it is reported, and the others are judged.
    println!(
        "the click at the very start is {}",
        if heard.iter().any(|&(second, _)| second == 0) {
            "heard"
        } else {
            "not heard"
        }
    );
    let judged: Vec<i64> = heard
        .iter()
        .filter(|&&(second, _)| second > 0)
        .map(|&(_, late)| late)
        .collect();
    let least = judged.iter().min().copied().unwrap_or(0);
    let most = judged.iter().max().copied().unwrap_or(0);
    let flashes_after = count.div_ceil(rate).saturating_sub(1);
    tally.check(
        judged.len() as u32 == flashes_after
            || (recovered && (judged.len() as u32).abs_diff(flashes_after) == 1),
        &format!(
            "a click for every flash after the first: {} for {flashes_after}",
            judged.len()
        ),
    );
    tally.check(
        least.abs().max(most.abs()) < i64::from(RATE / rate) && most - least < 48,
        &format!(
            "every click is within one picture of its flash and all alike to a thousandth of a second: from {:.2} to {:.2} ms after",
            least as f64 * 1000.0 / f64::from(RATE),
            most as f64 * 1000.0 / f64::from(RATE)
        ),
    );
    Ok(())
}

/// Every H.264 encoder Windows lists here, the graphics card's own and the software one.
unsafe fn h264_encoders() -> windows::core::Result<Vec<(&'static str, String)>> {
    let wanted = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: MFVideoFormat_H264,
    };
    let mut found = Vec::new();
    for (kind, flag) in [
        ("on the graphics card", MFT_ENUM_FLAG_HARDWARE),
        ("in software", MFT_ENUM_FLAG_SYNCMFT),
    ] {
        let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flag | MFT_ENUM_FLAG_SORTANDFILTER,
            None,
            Some(&wanted),
            &mut list,
            &mut count,
        )?;
        for n in 0..count as usize {
            if let Some(activate) = (*list.add(n)).take() {
                let mut text = PWSTR::null();
                let mut length = 0u32;
                let name = activate
                    .GetAllocatedString(&MFT_FRIENDLY_NAME_Attribute, &mut text, &mut length)
                    .map(|()| {
                        let name = text.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(text.0 as *const _));
                        name
                    })
                    .unwrap_or_else(|err| format!("with no name: {err}"));
                found.push((kind, name));
            }
        }
        CoTaskMemFree(Some(list as *const _));
    }
    Ok(found)
}

/// The bit rates, in kbit/s, at which Windows' AAC encoder takes 48 kHz stereo.
unsafe fn aac_at_48k_stereo() -> windows::core::Result<Vec<u32>> {
    let types = MFTranscodeGetAudioOutputAvailableTypes(
        &MFAudioFormat_AAC,
        (MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER).0 as u32,
        None,
    )?;
    let mut rates = Vec::new();
    for n in 0..types.GetElementCount()? {
        let kind: IMFMediaType = windows::core::Interface::cast(&types.GetElement(n)?)?;
        if kind.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)? == 48_000
            && kind.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? == 2
        {
            rates.push(kind.GetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND)? * 8 / 1000);
        }
    }
    rates.sort_unstable();
    rates.dedup();
    Ok(rates)
}
