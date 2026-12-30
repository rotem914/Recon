//! S5.7's check: the recorder, on the real screen.
//!
//! `--video-engine <folder>` puts the made picture of `synthetic.rs` in a window on top of
//! everything, counting thirty a second, and has the recorder record that part of the screen
//! the way a person's recording will be made: made ready, begun, paused, stopped, and ended
//! by everything that ends one. Every file is read back picture by picture, and a picture
//! that is not the window's FAILS: a lock screen, another display's picture, a black frame.
//!
//! `--only a,b` runs some parts. The parts that run by themselves: `basic`, `small`, `first`,
//! `cancel`, `down`, `notices`, `shutdown`, `quit`, `refused`, `blocked`, `killed`, `thirty`.
//! Those that are asked for by name: `long` with `--minutes`, which records for that long;
//! and the ones a person has a hand in, `lock`, `sleep` and `display-off`, which wait
//! `--wait` seconds for it, and `display`, which changes the display's size for a moment and
//! puts it back. The sound's own (S5.8), all of them played out loud: `clicks` and `fast`,
//! the flash and the click through `--click-minutes`; `clicks-mic`, the same judged by the
//! microphone, as loud as `--click-loud` says; and `words`, the first words. And `saver`,
//! the screen saver held off (C30). `--broken held|nocut|nocorrect|waits` puts a fault in,
//! to see the checks notice.
//!
//! The failures are named as what they are. Real: what Windows itself did. Put in on
//! purpose: a flag stood in for the card, the encoder or the disk. By a message: the
//! recorder's own window was sent what Windows sends.

use std::io::{BufRead, BufReader};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsW, GetMonitorInfoW, CDS_FULLSCREEN, CDS_TYPE,
    DEVMODEW, DISP_CHANGE_SUCCESSFUL, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
    MONITORINFOEXW,
};
use windows::Win32::Media::Audio::{IAudioClient, IAudioRenderClient, AUDCLNT_SHAREMODE_SHARED};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Power::{CallNtPowerInformation, SystemExecutionState};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SendMessageTimeoutW, SetCursorPos, SystemParametersInfoW, PBT_APMSUSPEND,
    PBT_POWERSETTINGCHANGE, SMTO_NORMAL, SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    WM_DISPLAYCHANGE, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE,
    WTS_SESSION_LOCK,
};

use super::boxes::{Kind, Walk};
use super::engine::{
    engine, recover, Ended, Faults, Outcome, Recovered, Refused, State, Wanted, Why, KEPT, LIMIT,
    LIMIT_SHUTTING_DOWN, UNFINISHED, WORKING,
};
use super::frames::Area;
use super::frames_check::{pump, Marker, PointerBack};
use super::judge::{Tally, Truth};
use super::kept::Working;
use super::listen::{Hearing, Sounds};
use super::media::Media;
use super::path::{Closing, Shape};
use super::reader::Reader;
use super::saver;
use super::sound::{Com, Device, Form, Source};
use super::synthetic::Synthetic;
use super::watch;
use crate::capture::coords::DesktopRect;

/// How large the window is. It stands on top of whatever the person at the computer is
/// doing, so it is small and out of the way (Rotem's ask of 2026-12-29): until then it was
/// 960 by 540 in the middle of the screen, and the figures measured before that are of that
/// size.
pub(super) const SIZE: (u32, u32) = (480, 270);

/// Where a window of a size stands: in the bottom left corner of what the display leaves
/// free of the taskbar, on odd places from the display's corner.
fn place(display: DesktopRect, size: (u32, u32)) -> (i32, i32) {
    let mut free = RECT::default();
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut free as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    let (left, bottom) = match asked {
        Ok(()) => (free.left, free.bottom),
        Err(_) => (display.x, display.y + display.height as i32),
    };
    let odd = |place: i32, corner: i32, step: i32| {
        if (place - corner) % 2 == 0 {
            place + step
        } else {
            place
        }
    };
    (
        odd(left + 1, display.x, 1),
        odd(bottom - size.1 as i32, display.y, -1),
    )
}

/// A window small enough for Windows' own encoder, which a picture under 256 px on a side
/// goes through, from memory.
const SMALL: (u32, u32) = (200, 120);

/// How many the window counts in a second: one for every picture of a file.
const COUNTS: f64 = 30.0;

pub struct Asked {
    pub folder: PathBuf,
    pub only: Option<String>,
    pub broken: Option<String>,
    pub minutes: f64,
    /// How long the flash and the click run.
    pub click_minutes: f64,
    /// How loud a click is played, of full; nothing for the part's own.
    pub loud: f64,
    pub wait: f64,
}

impl Asked {
    pub fn from(folder: String, value: impl Fn(&str) -> Option<String>) -> Asked {
        let number = |flag: &str, or: f64| value(flag).and_then(|n| n.parse().ok()).unwrap_or(or);
        Asked {
            folder: folder.into(),
            only: value("--only"),
            broken: value("--broken"),
            minutes: number("--minutes", 120.0),
            click_minutes: number("--click-minutes", 10.0),
            loud: number("--click-loud", 0.0),
            wait: number("--wait", 180.0),
        }
    }

    fn broken(&self, how: &str) -> bool {
        self.broken.as_deref() == Some(how)
    }
}

type Part = fn(&Asked, &Media, &mut Tally) -> Result<(), String>;

/// The parts that run by themselves, and after them those that are asked for by name.
const PARTS: [(&str, Part, bool); 25] = [
    ("counts", counts, false),
    ("clicks", clicks, false),
    ("fast", fast, false),
    ("clicks-mic", clicks_mic, false),
    ("words", words, false),
    ("saver", saver_held, false),
    ("basic", basic, true),
    ("sound", sound, true),
    ("small", small, true),
    ("first", first, true),
    ("cancel", cancel, true),
    ("down", down, true),
    ("notices", notices, true),
    ("shutdown", shutdown, true),
    ("quit", quit, true),
    ("refused", refused, true),
    ("blocked", blocked, true),
    ("killed", killed, true),
    ("thirty", thirty, true),
    ("blocked-inside", blocked_inside, false),
    ("long", long, false),
    ("lock", lock, false),
    ("sleep", sleep, false),
    ("display-off", display_off, false),
    ("display", display, false),
];

pub fn run(asked: &Asked) -> i32 {
    let mut tally = Tally::default();
    let named: Option<Vec<&str>> = asked.only.as_deref().map(|only| only.split(',').collect());
    match Media::start() {
        Ok(media) => {
            for (name, part, by_itself) in PARTS {
                let wanted = match &named {
                    Some(named) => named.contains(&name),
                    None => by_itself,
                };
                if !wanted {
                    continue;
                }
                println!("=== {name}");
                if saver::running() {
                    tally.check(
                        false,
                        "a screen saver is on the screen, so nothing of this part can be judged and it was not run",
                    );
                    continue;
                }
                if let Err(err) = part(asked, &media, &mut tally) {
                    tally.check(false, &err);
                }
            }
            // This thread read files through Windows' media parts and never leaves them.
            std::mem::forget(media);
        }
        Err(why) => tally.check(false, &why.to_string()),
    }
    tally.code()
}

/// `--only counts`: what each picture of `<folder>/recording.mp4` shows, for a person to
/// read when a file was judged wrong. It judges nothing and records nothing.
fn counts(asked: &Asked, media: &Media, _tally: &mut Tally) -> Result<(), String> {
    let file = asked.folder.join(KEPT);
    let shape = Shape::of(SIZE.0, SIZE.1);
    let truth = Truth::of(SIZE, (shape.width, shape.height)).ok_or("a picture to judge by")?;
    let reader = Reader::open(media, &file)?;
    let mut said = Vec::new();
    let mut before = None;
    let mut last = None;
    while let Some(picture) = reader.picture()? {
        let number = truth.number(&picture.held);
        said.push(match (number, before) {
            (None, _) => "?".to_string(),
            (Some(number), Some(before)) if number < before => {
                // The picture that went back, and the one before it, for a person to look at.
                let at = said.len();
                for (held, at) in [(Some(&picture), at), (last.as_ref(), at - 1)] {
                    if let Some(held) = held {
                        let _ = super::record_check::png(
                            &held.held,
                            &file.with_extension(format!("picture-{at}.png")),
                        );
                    }
                }
                format!("{number}!")
            }
            (Some(number), _) => number.to_string(),
        });
        before = number.or(before);
        last = Some(picture);
    }
    println!(
        "{}: {} pictures, a mark where one goes back: {}",
        file.display(),
        said.len(),
        said.join(" ")
    );
    Ok(())
}

/// A folder of this check's own, empty.
fn fresh(folder: &Path) -> Result<(), String> {
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).map_err(|err| format!("{}: {err}", folder.display()))
}

/// What Windows as a whole is being asked to keep awake: two for the display.
fn awake() -> Option<u32> {
    let mut state = 0u32;
    unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            None,
            0,
            Some((&mut state as *mut u32).cast()),
            4,
        )
    }
    .is_ok()
    .then_some(state)
}

/// The window that counts, and the part of the screen it covers.
pub(super) struct Scene {
    window: Marker,
    source: Synthetic,
    pub(super) rect: DesktopRect,
    shown: Instant,
    painted: u32,
    /// With one, a click is played at the instant the window begins each second's flash.
    clicker: Option<Clicker>,
    /// The longest nobody touched the computer while the window counted, in seconds, and
    /// whether a screen saver was seen on the screen.
    untouched: f64,
    saver: bool,
    _back: Option<PointerBack>,
}

impl Scene {
    pub(super) fn open() -> Result<Scene, String> {
        Scene::of(SIZE)
    }

    fn of(size: (u32, u32)) -> Result<Scene, String> {
        let corner = Area::of(DesktopRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        })?
        .display_rect;
        let (x, y) = place(corner, size);
        let rect = DesktopRect {
            x,
            y,
            width: size.0,
            height: size.1,
        };
        let mut source = Synthetic::new(size.0, size.1, false).ok_or("a picture for the window")?;
        // The pointer is moved only when it stands on the window, and put back.
        let mut at = POINT::default();
        let on_the_window = unsafe { GetCursorPos(&mut at) }.is_ok()
            && (rect.x..rect.x + size.0 as i32 + 1).contains(&at.x)
            && (rect.y..rect.y + size.1 as i32 + 1).contains(&at.y);
        let back = on_the_window.then(|| {
            let back = PointerBack::now();
            let _ = unsafe { SetCursorPos(rect.x + size.0 as i32 + 60, rect.y - 60) };
            back
        });
        let window = Marker::show(rect, (48, 48, 48), false, false)?;
        window.paint(source.frame(0));
        let mut scene = Scene {
            window,
            source,
            rect,
            shown: Instant::now(),
            painted: 0,
            clicker: None,
            untouched: 0.0,
            saver: false,
            _back: back,
        };
        scene.play(0.3);
        Ok(scene)
    }

    /// What the window shows now.
    fn number(&self) -> u32 {
        (self.shown.elapsed().as_secs_f64() * COUNTS) as u32
    }

    /// Keeps the window counting for so long.
    pub(super) fn play(&mut self, seconds: f64) {
        self.play_until(seconds, || false);
    }

    /// Keeps the window counting until `done` says so, or for so long at the most. Says
    /// whether it was done.
    fn play_until(&mut self, seconds: f64, mut done: impl FnMut() -> bool) -> bool {
        let until = Instant::now() + Duration::from_secs_f64(seconds);
        while Instant::now() < until {
            let number = self.number();
            if number != self.painted {
                let second = number / 30 != self.painted / 30;
                self.painted = number;
                self.window.paint(self.source.frame(number));
                if let (true, Some(clicker)) = (second, &self.clicker) {
                    clicker.click();
                }
                if second {
                    self.untouched = self.untouched.max(saver::untouched());
                    self.saver |= saver::running();
                }
            }
            pump();
            if done() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        false
    }

    /// Counts until a recording ends by itself, or for so long at the most.
    fn until_end(&mut self, seconds: f64) -> Option<Ended> {
        let mut ended = None;
        self.play_until(seconds, || {
            ended = engine().next_end(Duration::ZERO);
            ended.is_some()
        });
        ended
    }
}

/// A recording begun on the scene: when, and what the window showed then.
struct Take {
    began: Instant,
    number: u32,
}

/// Makes a recording ready while the window counts, as if the area were still being marked,
/// and begins it.
fn start(scene: &mut Scene, folder: &Path, faults: Faults) -> Result<Take, String> {
    fresh(folder)?;
    engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.to_path_buf(),
            pointer: false,
            sounds: Sounds::default(),
            faults,
        })
        .map_err(|refused| refused.to_string())?;
    scene.play(0.4);
    let number = scene.number();
    engine().begin()?;
    Ok(Take {
        began: Instant::now(),
        number,
    })
}

/// What every file of this check has to be: every picture the window's, none going back, and
/// its time running evenly from nothing. Gives the count each picture shows.
fn whole(file: &Path, media: &Media, tally: &mut Tally, what: &str) -> Result<Vec<u32>, String> {
    whole_of(SIZE, file, media, tally, what)
}

fn whole_of(
    size: (u32, u32),
    file: &Path,
    media: &Media,
    tally: &mut Tally,
    what: &str,
) -> Result<Vec<u32>, String> {
    let shape = Shape::of(size.0, size.1);
    let truth = Truth::of(size, (shape.width, shape.height)).ok_or("a picture to judge by")?;
    let reader = Reader::open(media, file)?;
    let mut read = Vec::new();
    let mut shown = false;
    while let Some(picture) = reader.picture()? {
        let number = truth.number(&picture.held);
        // What was there in the window's place, the first time it was not the window: for a
        // person to look at.
        if number.is_none() && !shown {
            shown = true;
            let _ =
                super::record_check::png(&picture.held, &file.with_extension("not-the-window.png"));
        }
        read.push(number);
    }
    let blank = read.iter().filter(|number| number.is_none()).count();
    tally.check(
        blank == 0 && !read.is_empty(),
        &match read.iter().position(Option::is_none) {
            None => format!(
                "{what}: every one of its {} pictures is the window's, counted and whole",
                read.len()
            ),
            Some(at) => format!(
                "{what}: every picture is the window's: {blank} of {} are not, the first at {at}",
                read.len()
            ),
        },
    );
    let numbers: Vec<u32> = read.into_iter().flatten().collect();
    let went_back: Vec<String> = numbers
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| pair[1] < pair[0])
        .map(|(n, pair)| format!("picture {} shows {} after {}", n + 1, pair[1], pair[0]))
        .collect();
    let back = went_back.len();
    let walk = Walk::of(file)?;
    let track = walk.track(Kind::Pictures).ok_or("a track of pictures")?;
    let each = u64::from(track.ticks) / u64::from(shape.rate);
    let (mut uneven, mut next) = (0, 0u64);
    for sample in &track.samples {
        uneven += usize::from(sample.time != next || u64::from(sample.lasts).abs_diff(each) > 1);
        next = sample.time + u64::from(sample.lasts);
    }
    tally.check(
        back == 0 && uneven == 0,
        &format!(
            "{what}: no picture goes back ({back}), and each begins where the one before ended, a thirtieth of a second on ({uneven} do not){}",
            if went_back.is_empty() {
                String::new()
            } else {
                format!(": {}", went_back.join("; "))
            }
        ),
    );
    let pictures = track.seconds(track.end());
    let sound = walk
        .track(Kind::Sound)
        .map(|sound| sound.seconds(sound.end()));
    let apart = sound.map(|sound| (sound - pictures) * 1000.0);
    tally.check(
        apart.is_some_and(|apart| apart.abs() <= 1000.0 / COUNTS),
        &match apart {
            Some(apart) => format!(
                "{what}: its sound and its pictures end within one picture of each other: the sound {apart:+.1} ms after the pictures"
            ),
            None => format!("{what}: it has a track of sound: it has none"),
        },
    );
    Ok(numbers)
}

/// The file a recording was kept as, or why it was not.
fn kept_file(ended: &Ended) -> Result<(&Path, usize, u64), String> {
    match &ended.outcome {
        Outcome::Kept {
            file,
            pictures,
            bytes,
        } => Ok((file, *pictures, *bytes)),
        other => Err(format!("the recording was not kept: {other:?}")),
    }
}

fn measured(ended: &Ended) -> String {
    let report = &ended.report;
    format!(
        "{} pictures drawn anew and {} handed over again, {} frames having come that said a moment no later than one before them; the latest {:.1} ms after its tick; a picture took {:.1} ms at the most to convert and hand over; the writer was {} pictures and {} bytes behind at the most; the file put on the disk {} times, {:.1} ms at the longest{}; closed in {:.0} ms and kept in {:.0} ms",
        report.converted,
        report.again,
        report.back,
        report.latest,
        report.longest,
        report.behind.0,
        report.behind.1,
        report.flushes,
        report.slowest_flush,
        match &report.flushing {
            Some(said) => format!(" ({said})"),
            None => String::new(),
        },
        ended.closing * 1000.0,
        ended.keeping * 1000.0
    )
}

/// Made ready, begun, paused, resumed, stopped.
fn basic(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("basic");
    let mut scene = Scene::open()?;
    let before = awake();
    fresh(&folder)?;
    let ready = engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.clone(),
            pointer: false,
            sounds: Sounds::default(),
            faults: Faults::default(),
        })
        .map_err(|refused| refused.to_string())?;
    println!(
        "made ready in {:.0} ms: {}x{} at {} a second, on {}; on the pictures' way: {}; the border asked off: {:?}, switched: {:?}, still drawn: {:?}",
        ready.took.as_secs_f64() * 1000.0,
        ready.shape.width,
        ready.shape.height,
        ready.shape.rate,
        ready.card,
        ready.transforms.join(", "),
        ready.border.asked,
        ready.border.switched,
        ready.border.required
    );
    scene.play(0.6);
    let number = scene.number();
    let asking = Instant::now();
    engine().begin()?;
    let began = Instant::now();
    println!(
        "begun {:.1} ms after it was asked",
        asking.elapsed().as_secs_f64() * 1000.0
    );
    scene.play(2.0);
    let during = awake();
    engine().pause()?;
    let pausing = Instant::now();
    scene.play(1.0);
    engine().resume()?;
    let paused = pausing.elapsed();
    scene.play(2.0);
    let clock = (began.elapsed() - paused).as_secs_f64();
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    scene.play(0.3);
    let after = awake();
    tally.check(
        stopped.closed.is_ok() && stopped.inside < LIMIT,
        &format!(
            "Stop answers with the file closed, in {:.0} ms where it has {} s{}",
            stopped.inside.as_secs_f64() * 1000.0,
            LIMIT.as_secs(),
            match &stopped.closed {
                Ok(()) => String::new(),
                Err(why) => format!(": {why}"),
            }
        ),
    );
    let (file, pictures, bytes) = kept_file(&ended)?;
    tally.check(
        ended.why == Why::Stopped
            && file.exists()
            && !folder.join(WORKING).exists()
            && !folder.join(UNFINISHED).exists(),
        &format!(
            "kept under its lasting name, {:.2} MB, with the working file and the unfinished one gone",
            bytes as f64 / 1e6
        ),
    );
    let owed = clock * COUNTS;
    tally.check(
        (pictures as f64 - owed).abs() <= 2.0,
        &format!(
            "a picture for every tick of the recording's own clock, the pause taken out: {pictures} for {owed:.1}"
        ),
    );
    let numbers = whole(file, media, tally, "the kept file")?;
    let jumps: Vec<u32> = numbers
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .filter(|step| *step > 8)
        .collect();
    let out = paused.as_secs_f64() * COUNTS;
    tally.check(
        jumps.len() == 1 && (f64::from(jumps[0]) - out).abs() <= 4.0,
        &format!(
            "the pause is out of the file: the window's count jumps once, by {jumps:?}, where it was paused for {out:.0} counts, and the file's time runs on evenly across it"
        ),
    );
    tally.check(
        numbers.first().is_some_and(|first| first.abs_diff(number) <= 2),
        &format!(
            "the picture starts at the release: the first shows count {:?}, and the window showed {number} then",
            numbers.first()
        ),
    );
    tally.check(
        ended.report.awake & 2 != 0 && during.is_some_and(|state| state & 2 != 0) && after == before,
        &format!(
            "the display is asked to stay on while it records, and let go after: the recorder's own request, as Windows hands it back at the end, is {:#x}, where 2 is the display; Windows as a whole says {before:?} before, {during:?} meanwhile and {after:?} after{}",
            ended.report.awake,
            if before.is_some_and(|state| state & 2 != 0) {
                ", so something else was keeping it on as well and the recorder's part cannot be told from it there"
            } else {
                ""
            }
        ),
    );
    println!(
        "measured: {} pictures by Stop's count, {:.2} s on the recording's own clock; {}",
        stopped.pictures,
        ended.seconds,
        measured(&ended)
    );
    let before = std::fs::read(file).map_err(|err| err.to_string())?;
    let second = engine().prepare(Wanted {
        rect: scene.rect,
        folder: folder.clone(),
        pointer: false,
        sounds: Sounds::default(),
        faults: Faults::default(),
    });
    tally.check(
        second.is_err()
            && engine().state() == State::Idle
            && std::fs::read(file).is_ok_and(|after| after == before)
            && !folder.join(WORKING).exists(),
        &format!(
            "a folder that holds a recording takes no second one, and the first is left byte for byte: {}",
            match &second {
                Ok(_) => "a second was made ready".to_string(),
                Err(why) => format!("\"{why}\""),
            }
        ),
    );
    Ok(())
}

/// Both sounds listened to through a recording with a pause in it. It plays nothing: the
/// microphone hears the room, and the computer's sound is whatever is playing, or nothing.
/// The file is let go once it is judged, since it holds the room's sound.
fn sound(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("sound");
    let mut scene = Scene::open()?;
    fresh(&folder)?;
    engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.clone(),
            pointer: false,
            sounds: Sounds {
                microphone: true,
                computer: true,
            },
            faults: Faults::default(),
        })
        .map_err(|refused| refused.to_string())?;
    scene.play(0.8);
    engine().begin()?;
    let began = Instant::now();
    scene.play(3.0);
    engine().pause()?;
    let pausing = Instant::now();
    scene.play(1.0);
    engine().resume()?;
    let paused = pausing.elapsed();
    scene.play(3.0);
    let clock = (began.elapsed() - paused).as_secs_f64();
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    let (file, pictures, _) = kept_file(&ended)?;
    whole(file, media, tally, "the file with both sounds")?;
    for heard in &ended.report.sound {
        println!(
            "{}: {} at the end; {} packets, {} of them stamped anew, opened {} times, deaf {} times{}; laid {} samples, {:.2} s; laid anew {:?}; {} gaps; {} samples too late; its stamps at the furthest {:.1} ms from its count{}",
            heard.source,
            heard.state,
            heard.listened.packets,
            heard.listened.restamped,
            heard.listened.opened,
            heard.listened.deaf,
            match heard.listened.undone {
                Some((least, most)) => format!(", the volume undone {least:.2} to {most:.2} times"),
                None => String::new(),
            },
            heard.laid.samples,
            heard.laid.samples as f64 / 48_000.0,
            heard.laid.anchored,
            heard.laid.gaps,
            heard.laid.late,
            heard.laid.furthest as f64 / 48.0,
            match &heard.listened.said {
                Some(said) => format!("; Windows said: {said}"),
                None => String::new(),
            }
        );
    }
    let microphone = ended
        .report
        .sound
        .iter()
        .find(|heard| heard.source == Source::Microphone);
    tally.check(
        stopped.closed.is_ok()
            && microphone.is_some_and(|heard| {
                heard.state == Hearing::Live
                    && (heard.laid.samples as f64 / 48_000.0 - clock).abs() < 0.15
                    && heard.laid.anchored.is_empty()
                    && heard.laid.late == 0
            }),
        &format!(
            "the microphone is in the file from the release to Stop with the pause out: {:.2} s of it laid for {clock:.2} s of recording, {pictures} pictures, nothing laid anew and nothing too late",
            microphone.map_or(0.0, |heard| heard.laid.samples as f64 / 48_000.0)
        ),
    );
    let reader = Reader::open(media, file)?;
    // The whole of the sound, its left side.
    let (_, left) = reader.sound()?;
    let samples = left.len();
    let loudest = left
        .iter()
        .map(|one| i32::from(*one).abs())
        .max()
        .unwrap_or(0);
    tally.check(
        (samples as f64 / 48_000.0 - clock).abs() < 0.15 && loudest > 0,
        &format!(
            "read back, the file's sound runs {:.2} s and is not silence: its loudest sample is {loudest} of 32767",
            samples as f64 / 48_000.0
        ),
    );
    drop(reader);
    let gone = std::fs::remove_file(file).is_ok();
    tally.check(
        gone,
        "the file, which holds the room's sound, is let go once judged",
    );
    Ok(())
}

/// A first frame that comes late, and one that never comes.
fn first(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("first-late");
    let mut scene = Scene::open()?;
    let take = start(
        &mut scene,
        &folder,
        Faults {
            withhold: Some(2.0),
            ..Faults::default()
        },
    )?;
    scene.play(4.0);
    let clock = take.began.elapsed().as_secs_f64();
    engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    let (file, pictures, _) = kept_file(&ended)?;
    let numbers = whole(file, media, tally, "a first frame two seconds late")?;
    let same = numbers
        .iter()
        .take_while(|number| Some(*number) == numbers.first())
        .count();
    tally.check(
        (pictures as f64 - clock * COUNTS).abs() <= 2.0 && (58..=68).contains(&same),
        &format!(
            "with every frame withheld for two seconds from the release (put in on purpose), the file still starts at the release: {pictures} pictures for {:.1} ticks, the first {same} of them the frame that came, count {:?} where the window showed {} at the release",
            clock * COUNTS,
            numbers.first(),
            take.number
        ),
    );

    let folder = asked.folder.join("first-never");
    let take = start(
        &mut scene,
        &folder,
        Faults {
            withhold: Some(f64::INFINITY),
            ..Faults::default()
        },
    )?;
    let ended = scene
        .until_end(8.0)
        .ok_or("with no frame at all, nothing ended the recording")?;
    let after = take.began.elapsed().as_secs_f64();
    tally.check(
        ended.why == Why::NoFrames
            && (2.9..4.0).contains(&after)
            && ended.outcome == Outcome::Nothing
            && !folder.join(WORKING).exists()
            && !folder.join(KEPT).exists(),
        &format!(
            "with no frame at all (put in on purpose), the recording ends by itself {after:.2} s after the release and leaves no file ({:?}): \"{}\"",
            ended.outcome, ended.why
        ),
    );
    Ok(())
}

/// A selection given up: nothing is kept, and the next one starts clean.
fn cancel(asked: &Asked, _media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("cancel");
    let mut scene = Scene::open()?;
    fresh(&folder)?;
    let rect = scene.rect;
    let wanted = || Wanted {
        rect,
        folder: folder.clone(),
        pointer: false,
        sounds: Sounds::default(),
        faults: Faults::default(),
    };
    let first = wanted();
    engine().prepare(first).map_err(|why| why.to_string())?;
    scene.play(0.8);
    engine().cancel()?;
    let left: Vec<String> = std::fs::read_dir(&folder)
        .map_err(|err| err.to_string())?
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    let again = engine().prepare(wanted());
    let cancelled = engine().cancel();
    tally.check(
        left.is_empty()
            && again.is_ok()
            && cancelled.is_ok()
            && engine().state() == State::Idle
            && engine().next_end(Duration::from_millis(200)).is_none(),
        &format!(
            "a recording made ready and given up keeps nothing: its folder holds {left:?}, the same folder takes the next one ({}), and no recording is said to have ended",
            match &again {
                Ok(_) => "made ready".to_string(),
                Err(why) => why.to_string(),
            }
        ),
    );
    Ok(())
}

/// One recording that something ends: what ended it, when, and what is in the file.
fn ends_by_itself(
    scene: &mut Scene,
    folder: &Path,
    faults: Faults,
    act: Option<&dyn Fn()>,
) -> Result<(Ended, f64), String> {
    let take = start(scene, folder, faults)?;
    if let Some(act) = act {
        scene.play(2.0);
        act();
    }
    let ended = scene.until_end(12.0).ok_or("nothing ended the recording")?;
    Ok((ended, take.began.elapsed().as_secs_f64()))
}

/// A failure a flag stands in for: a folder's name, what it is, the flag, and the end it
/// has to be said as.
type Planted = (&'static str, &'static str, Faults, fn(&Why) -> bool, f64);

/// The failures a flag stands in for.
fn down(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let mut scene = Scene::open()?;
    let cases: [Planted; 5] = [
        (
            "closed",
            "Windows closing the capture",
            Faults {
                capture_closes: Some(2.0),
                ..Faults::default()
            },
            |why| *why == Why::CaptureClosed,
            3.0,
        ),
        (
            "card",
            "the graphics card lost",
            Faults {
                card_lost: Some(2.0),
                ..Faults::default()
            },
            |why| matches!(why, Why::Card(_)),
            3.0,
        ),
        (
            "encoder",
            "the encoder refusing a picture",
            Faults {
                encoder_dies: Some(2.0),
                ..Faults::default()
            },
            |why| matches!(why, Why::Encoder(_)),
            3.0,
        ),
        (
            "disk",
            "the disk's floor set a gigabyte above the room there is",
            Faults {
                floor_above_free: Some(1 << 30),
                ..Faults::default()
            },
            |why| *why == Why::DiskFull,
            3.0,
        ),
        // The recorder's thread held for six seconds over one picture, as a computer that
        // slept with no notice would hold it: the stretch is not filled with one picture.
        (
            "stood",
            "the recorder held up for six seconds",
            Faults {
                writer_blocks: Some((2.0, 6.0)),
                ..Faults::default()
            },
            |why| matches!(why, Why::StoodStill(_)),
            9.0,
        ),
    ];
    for (name, what, faults, expected, by) in cases {
        let folder = asked.folder.join(format!("down-{name}"));
        let (ended, after) = ends_by_itself(&mut scene, &folder, faults, None)?;
        let (file, pictures, _) = kept_file(&ended)?;
        tally.check(
            expected(&ended.why)
                && pictures == ended.pictures as usize
                && after < by
                && pictures <= 70,
            &format!(
                "{what} (put in on purpose) ends the recording by itself, {after:.2} s in, and it is kept: {pictures} pictures of the {} handed over; \"{}\"",
                ended.pictures, ended.why
            ),
        );
        whole(file, media, tally, what)?;
    }
    Ok(())
}

/// A display state as Windows sends it with a power notice.
#[repr(C)]
struct DisplaySetting {
    setting: GUID,
    length: u32,
    state: u32,
}

/// Sends the recorder's own window what Windows sends, and waits for it to be heard.
fn tell(message: u32, wparam: usize, lparam: isize) -> Result<isize, String> {
    let window = watch::window().ok_or("the recorder has no window")?;
    let mut answer = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            message,
            WPARAM(wparam),
            LPARAM(lparam),
            SMTO_NORMAL,
            10_000,
            Some(&mut answer),
        )
    };
    if sent.0 == 0 {
        return Err("the recorder's window did not answer in ten seconds".to_string());
    }
    Ok(answer as isize)
}

/// What Windows tells the recorder's window, sent to it by this check.
fn notices(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let mut scene = Scene::open()?;
    let off = DisplaySetting {
        setting: watch::DISPLAY_STATE,
        length: 4,
        state: 0,
    };
    let off = &off as *const DisplaySetting as isize;
    let cases: [(&str, &str, u32, usize, isize, Why); 4] = [
        (
            "lock",
            "a lock",
            WM_WTSSESSION_CHANGE,
            WTS_SESSION_LOCK as usize,
            0,
            Why::Locked,
        ),
        (
            "display",
            "a changed display",
            WM_DISPLAYCHANGE,
            32,
            0,
            Why::DisplayChanged,
        ),
        (
            "sleep",
            "going to sleep",
            WM_POWERBROADCAST,
            PBT_APMSUSPEND as usize,
            0,
            Why::Slept,
        ),
        (
            "display-off",
            "the display switched off",
            WM_POWERBROADCAST,
            PBT_POWERSETTINGCHANGE as usize,
            off,
            Why::DisplayOff,
        ),
    ];
    for (name, what, message, wparam, lparam, expected) in cases {
        let folder = asked.folder.join(format!("notice-{name}"));
        let told = std::cell::Cell::new(None);
        let (ended, after) = ends_by_itself(
            &mut scene,
            &folder,
            Faults {
                no_cut: asked.broken("nocut"),
                ..Faults::default()
            },
            Some(&|| {
                told.set(Some((Instant::now(), tell(message, wparam, lparam))));
            }),
        )?;
        let (at, heard) = told.take().ok_or("the notice was never sent")?;
        let ending = at.elapsed().as_secs_f64();
        heard?;
        let (file, pictures, _) = kept_file(&ended)?;
        // A lock's notice comes after the lock, so the last half second is taken off.
        let cut = if expected == Why::Locked { 15 } else { 0 };
        tally.check(
            ended.why == expected
                && pictures + cut == ended.pictures as usize
                && ending < 1.5,
            &format!(
                "{what} (by a message to the recorder's own window) ends the recording, {after:.2} s in, and it is closed and kept {:.0} ms after the notice: {pictures} pictures of the {} handed over{}; \"{}\"",
                ending * 1000.0,
                ended.pictures,
                if cut > 0 { ", its last half second taken off" } else { "" },
                ended.why
            ),
        );
        whole(file, media, tally, what)?;
    }
    Ok(())
}

/// Windows shutting down: the file is closed before Windows is answered, and kept at the
/// next start.
fn shutdown(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("shutdown");
    let mut scene = Scene::open()?;
    start(&mut scene, &folder, Faults::default())?;
    scene.play(2.5);
    let since = Instant::now();
    let answer = tell(WM_QUERYENDSESSION, 0, 0)?;
    let took = since.elapsed();
    let ended = engine()
        .next_end(Duration::from_secs(10))
        .ok_or("the recording never ended")?;
    let left = matches!(ended.outcome, Outcome::Left { .. });
    let closed = Working::open(&folder.join(WORKING)).map(|found| found.closed);
    tally.check(
        answer == 1
            && took < LIMIT_SHUTTING_DOWN + Duration::from_millis(500)
            && ended.why == Why::ShuttingDown
            && left
            && closed == Ok(true)
            && !folder.join(KEPT).exists(),
        &format!(
            "asked whether Windows may shut down (by a message to the recorder's own window), the recorder closes the working file first and says yes {:.0} ms later, where it has {} s; the file is left closed for the next start, not yet kept ({:?}, closed: {closed:?}); \"{}\"",
            took.as_secs_f64() * 1000.0,
            LIMIT_SHUTTING_DOWN.as_secs(),
            ended.outcome,
            ended.why
        ),
    );
    let over_it = engine().prepare(Wanted {
        rect: scene.rect,
        folder: folder.clone(),
        pointer: false,
        sounds: Sounds::default(),
        faults: Faults::default(),
    });
    tally.check(
        over_it.is_err() && folder.join(WORKING).exists(),
        &format!(
            "and no recording is begun over the one left there: {}",
            match &over_it {
                Ok(_) => "one was made ready".to_string(),
                Err(why) => format!("\"{why}\""),
            }
        ),
    );
    drop(scene);
    let found = recover(&folder)?;
    let Recovered::Kept {
        file,
        pictures,
        closed,
        ..
    } = &found
    else {
        return Err(format!("the next start did not keep it: {found:?}"));
    };
    tally.check(
        *closed && *pictures == ended.pictures as usize && !folder.join(WORKING).exists(),
        &format!(
            "the next start proves the file the writer closed, sample by sample, and keeps it: {pictures} pictures of the {} handed over",
            ended.pictures
        ),
    );
    whole(file, media, tally, "the file kept at the next start")?;
    Ok(())
}

/// Quit: a full Stop first.
fn quit(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("quit");
    let mut scene = Scene::open()?;
    start(&mut scene, &folder, Faults::default())?;
    scene.play(2.5);
    let since = Instant::now();
    let ended = engine().quit().ok_or("Quit found no recording to stop")?;
    let took = since.elapsed();
    let (file, pictures, _) = kept_file(&ended)?;
    tally.check(
        ended.why == Why::Quit && !folder.join(WORKING).exists(),
        &format!(
            "Quit stops the recording in full before it answers, {:.0} ms later: {pictures} pictures kept; \"{}\"",
            took.as_secs_f64() * 1000.0,
            ended.why
        ),
    );
    whole(file, media, tally, "the file Quit kept")?;

    let folder = asked.folder.join("stopped-paused");
    start(&mut scene, &folder, Faults::default())?;
    scene.play(1.5);
    engine().pause()?;
    scene.play(1.0);
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    let (file, pictures, _) = kept_file(&ended)?;
    tally.check(
        stopped.closed.is_ok() && pictures.abs_diff(45) <= 2,
        &format!(
            "stopped while it is paused, a recording is kept as far as the pause: {pictures} pictures for a second and a half"
        ),
    );
    whole(file, media, tally, "the file stopped while paused")?;
    Ok(())
}

/// A small area, which Windows' own encoder draws, from memory.
fn small(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("small");
    let mut scene = Scene::of(SMALL)?;
    fresh(&folder)?;
    let ready = engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.clone(),
            pointer: false,
            sounds: Sounds::default(),
            // A frame comes whenever anything on the display changes, so on a screen in use
            // one comes at every tick. Withheld for the first second, the one that then
            // comes is handed over again for every tick it missed.
            faults: Faults {
                withhold: Some(1.0),
                ..Faults::default()
            },
        })
        .map_err(|refused| refused.to_string())?;
    scene.play(0.4);
    engine().begin()?;
    let began = Instant::now();
    scene.play(3.0);
    let clock = began.elapsed().as_secs_f64();
    engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    let (file, pictures, _) = kept_file(&ended)?;
    tally.check(
        (pictures as f64 - clock * COUNTS).abs() <= 2.0
            && (28..=34).contains(&ended.report.again)
            && ready.transforms.iter().all(|name| !name.contains("NVIDIA")),
        &format!(
            "an area of {}x{} is drawn by Windows' own encoder, from memory ({}): {pictures} pictures for {:.1} ticks, {} of them the first frame again, which was withheld for a second (put in on purpose)",
            SMALL.0,
            SMALL.1,
            ready.transforms.join(", "),
            clock * COUNTS,
            ended.report.again
        ),
    );
    whole_of(SMALL, file, media, tally, "the small area's file")?;
    Ok(())
}

/// Whether a file can be opened by one program alone: nobody else has it.
fn alone(file: &Path) -> Result<(), String> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(file)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// A writer that refuses to close: the file is let go all the same, for the next start.
fn refused(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("refused");
    let mut scene = Scene::open()?;
    let closing = if asked.broken("held") {
        Closing::AtOnce
    } else {
        Closing::Refused
    };
    start(
        &mut scene,
        &folder,
        Faults {
            closing: Some(closing),
            ..Faults::default()
        },
    )?;
    scene.play(2.5);
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(10))
        .ok_or("the recording never ended")?;
    drop(scene);
    let working = folder.join(WORKING);
    let free = alone(&working);
    tally.check(
        stopped.closed.is_err() && matches!(ended.outcome, Outcome::Left { .. }) && free.is_ok(),
        &format!(
            "with the writer refusing to close (put in on purpose), Stop says so in {:.0} ms and the working file is left for the next start, let go: {}",
            stopped.inside.as_secs_f64() * 1000.0,
            match &free {
                Ok(()) => "Recon can open it alone".to_string(),
                Err(why) => format!("it is still held ({why})"),
            }
        ),
    );
    let found = recover(&folder)?;
    let Recovered::Kept { file, pictures, .. } = &found else {
        return Err(format!("the next start did not keep it: {found:?}"));
    };
    tally.check(
        *pictures + 20 >= ended.pictures as usize,
        &format!(
            "the next start keeps it: {pictures} pictures of the {} handed over",
            ended.pictures
        ),
    );
    whole(file, media, tally, "the file kept after the refusal")?;
    Ok(())
}

/// This program started again with other words, its output passed on line by line.
fn again(words: &[&str]) -> Result<std::process::Child, String> {
    let program = std::env::current_exe().map_err(|err| err.to_string())?;
    Command::new(program)
        .args(words)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|err| format!("this program started again: {err}"))
}

/// A writer that hangs: Stop answers at its limit all the same. In a program of its own,
/// since the recorder's thread is left hanging.
fn blocked(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let name = asked.folder.display().to_string();
    let mut child = again(&["--video-engine", &name, "--only", "blocked-inside"])?;
    let said = BufReader::new(child.stdout.take().ok_or("its output")?);
    for line in said.lines().map_while(Result::ok) {
        println!("    {line}");
    }
    let code = child.wait().map_err(|err| err.to_string())?;
    tally.check(
        code.success(),
        "the run with the writer hanging, in a program of its own, passed every line above",
    );
    let folder = asked.folder.join("blocked");
    let found = recover(&folder)?;
    let Recovered::Kept {
        file,
        pictures,
        closed,
        ..
    } = &found
    else {
        return Err(format!("the next start did not keep it: {found:?}"));
    };
    tally.check(
        // Sixty were handed over by then. The sound runs a tenth of a second behind them, and
        // the file is written in fragments of a third of a second that need both.
        !closed && *pictures >= 30,
        &format!(
            "the next start keeps what the hanging writer had put in the file: {pictures} pictures of the sixty handed over, a second at the most lost, from a file nobody closed"
        ),
    );
    whole(file, media, tally, "the file kept after the hang")?;
    Ok(())
}

fn blocked_inside(asked: &Asked, _media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("blocked");
    let mut scene = Scene::open()?;
    start(
        &mut scene,
        &folder,
        Faults {
            writer_blocks: Some((2.0, 600.0)),
            ..Faults::default()
        },
    )?;
    scene.play(3.0);
    let stopped = engine().stop();
    let ended = engine().next_end(Duration::from_secs(2));
    let over = LIMIT + Duration::from_millis(500);
    tally.check(
        stopped.closed.is_err() && (LIMIT..over).contains(&stopped.inside),
        &format!(
            "with the writer hanging on one picture (put in on purpose), Stop still answers, {:.2} s later where its limit is {} s: {}",
            stopped.inside.as_secs_f64(),
            LIMIT.as_secs(),
            stopped.closed.clone().err().unwrap_or_default()
        ),
    );
    tally.check(
        ended
            .as_ref()
            .is_some_and(|ended| matches!(ended.outcome, Outcome::Left { .. }))
            && folder.join(WORKING).exists(),
        "the working file is left where it is, for the next start",
    );
    let next = engine().prepare(Wanted {
        rect: scene.rect,
        folder: asked.folder.join("blocked-next"),
        pointer: false,
        sounds: Sounds::default(),
        faults: Faults::default(),
    });
    tally.check(
        matches!(next, Err(Refused::Busy(_))),
        &format!(
            "and no recording is begun on top of the one still hanging: {}",
            match &next {
                Ok(_) => "one was made ready".to_string(),
                Err(why) => format!("\"{why}\""),
            }
        ),
    );
    Ok(())
}

/// A recording program ended in the middle, as a crash would end it, with a pause in what
/// it had recorded.
fn killed(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("killed");
    fresh(&folder)?;
    let name = folder.display().to_string();
    let mut child = again(&["--video-engine-child", &name])?;
    let mut said = BufReader::new(child.stdout.take().ok_or("its output")?);
    let mut line = String::new();
    while line.trim() != "recording" {
        line.clear();
        if said.read_line(&mut line).map_err(|err| err.to_string())? == 0 {
            return Err("the recording program ended before it began".to_string());
        }
    }
    let since = Instant::now();
    // It pauses from two seconds to three, by its own clock.
    std::thread::sleep(Duration::from_secs(6));
    let held = recover(&folder)?;
    child.kill().map_err(|err| format!("ending it: {err}"))?;
    let ran = since.elapsed().as_secs_f64();
    let _ = child.wait();
    tally.check(
        held == Recovered::InUse,
        &format!(
            "while a recording is being made, its working file is not taken for an orphan: {held:?}"
        ),
    );
    let found = recover(&folder)?;
    let Recovered::Kept {
        file,
        pictures,
        closed,
        stopped,
        ..
    } = &found
    else {
        return Err(format!("the next start did not keep it: {found:?}"));
    };
    let owed = (ran - 1.0) * COUNTS;
    tally.check(
        !closed && (*pictures as f64) >= owed - 45.0 && (*pictures as f64) <= owed + 2.0,
        &format!(
            "ended {ran:.2} s in, as a crash would end it (real: the program was killed), the next start keeps all but the last moments: {pictures} pictures for the {owed:.0} recorded by then, a second and a half allowed{}",
            match stopped {
                Some(why) => format!("; the working file stopped at {why}"),
                None => String::new(),
            }
        ),
    );
    let numbers = whole(file, media, tally, "the file kept after the crash")?;
    let jumps: Vec<u32> = numbers
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .filter(|step| *step > 8)
        .collect();
    tally.check(
        jumps.len() == 1 && jumps[0].abs_diff(30) <= 5,
        &format!(
            "and the pause in it is still out of the file: the window's count jumps once, by {jumps:?}, for a second's pause"
        ),
    );
    Ok(())
}

/// `--video-engine-child <folder>`: records the window with a pause from two seconds to
/// three, and goes on until it is ended from outside.
pub fn child(folder: &Path) -> i32 {
    let recording = || -> Result<(), String> {
        let mut scene = Scene::open()?;
        start(&mut scene, folder, Faults::default())?;
        println!("recording");
        scene.play(2.0);
        engine().pause()?;
        scene.play(1.0);
        engine().resume()?;
        scene.play(120.0);
        engine().stop();
        Ok(())
    };
    match recording() {
        Ok(()) => 0,
        Err(why) => {
            println!("FAIL {why}");
            1
        }
    }
}

/// This program's own memory, in megabytes.
fn memory() -> f64 {
    crate::measure::counters(std::process::id()).map_or(0.0, |(private, _)| private as f64 / 1e6)
}

/// The slope of the line that fits best, per step.
fn slope(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let (mean_x, mean_y) = ((n - 1.0) / 2.0, values.iter().sum::<f64>() / n);
    let (mut over, mut under) = (0.0, 0.0);
    for (x, y) in values.iter().enumerate() {
        over += (x as f64 - mean_x) * (y - mean_y);
        under += (x as f64 - mean_x).powi(2);
    }
    if under == 0.0 {
        0.0
    } else {
        over / under
    }
}

/// Thirty recordings in one program: a tray program records many times in one run.
fn thirty(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let mut scene = Scene::open()?;
    let mut after = Vec::new();
    let (mut kept, mut short) = (0, 0);
    let mut last = None;
    for n in 1..=30 {
        let folder = asked.folder.join(format!("thirty-{n:02}"));
        start(&mut scene, &folder, Faults::default())?;
        scene.play(5.0);
        engine().stop();
        let ended = engine()
            .next_end(Duration::from_secs(30))
            .ok_or(format!("recording {n} never ended"))?;
        if let Ok((file, pictures, _)) = kept_file(&ended) {
            kept += 1;
            short += usize::from(pictures.abs_diff(150) > 3);
            if n == 1 || n == 30 {
                last = Some(file.to_path_buf());
                let counts = whole(file, media, tally, &format!("recording {n} of thirty"))?;
                if counts.windows(2).any(|pair| pair[1] < pair[0]) {
                    println!("recording {n}, of itself: {}", measured(&ended));
                }
            }
        }
        after.push(memory());
    }
    tally.check(
        kept == 30 && short == 0 && last.is_some(),
        &format!(
            "thirty recordings of five seconds in one program, one after the other: {kept} kept, {short} of them not five seconds long"
        ),
    );
    let grown = slope(&after[4..]) * 25.0;
    tally.check(
        grown < 16.0,
        &format!(
            "its memory is flat from the fifth to the thirtieth: {:.1} MB after the fifth and {:.1} after the thirtieth, {grown:+.1} MB over the twenty-five by the line that fits them, where 16 would be a leak; after each: {}",
            after[4],
            after[29],
            after
                .iter()
                .map(|mb| format!("{mb:.0}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
    );
    Ok(())
}

/// One long recording: its size, whether its clock holds, and how long Stop takes.
fn long(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("long");
    let mut scene = Scene::open()?;
    let take = start(&mut scene, &folder, Faults::default())?;
    let total = asked.minutes * 60.0;
    let mut said = 0.0;
    while take.began.elapsed().as_secs_f64() < total {
        let left = total - take.began.elapsed().as_secs_f64();
        if let Some(ended) = scene.until_end(left.min(10.0)) {
            return Err(format!(
                "the recording ended by itself {:.0} s in: {}",
                take.began.elapsed().as_secs_f64(),
                ended.why
            ));
        }
        let at = take.began.elapsed().as_secs_f64();
        if at - said >= 600.0 {
            said = at;
            println!(
                "{:.0} minutes in: the working file is {:.1} MB, this program {:.0} MB",
                at / 60.0,
                std::fs::metadata(folder.join(WORKING)).map_or(0.0, |it| it.len() as f64 / 1e6),
                memory()
            );
        }
    }
    let clock = take.began.elapsed().as_secs_f64();
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(600))
        .ok_or("the recording never ended")?;
    drop(scene);
    let (file, pictures, bytes) = kept_file(&ended)?;
    let off = pictures as f64 - clock * COUNTS;
    tally.check(
        stopped.closed.is_ok() && off.abs() <= 2.0,
        &format!(
            "a recording of {:.1} minutes holds its clock: {pictures} pictures for {:.1} ticks, {off:+.1}; {:.1} MB; from Stop to the file closed {:.2} s, and kept {:.2} s after that",
            clock / 60.0,
            clock * COUNTS,
            bytes as f64 / 1e6,
            ended.closing,
            ended.keeping
        ),
    );
    println!("measured: {}", measured(&ended));
    whole(file, media, tally, "the long recording")?;
    Ok(())
}

/// A recording that waits for something a person does to the computer, or that this check
/// does to it for real.
fn real(
    asked: &Asked,
    media: &Media,
    tally: &mut Tally,
    name: &str,
    expected: Why,
    act: Option<&dyn Fn() -> Result<String, String>>,
) -> Result<(), String> {
    let folder = asked.folder.join(format!("real-{name}"));
    let mut scene = Scene::open()?;
    let take = start(
        &mut scene,
        &folder,
        Faults {
            no_cut: asked.broken("nocut"),
            ..Faults::default()
        },
    )?;
    println!("recording, and waiting {:.0} s for it", asked.wait);
    let mut did = None;
    if let Some(act) = act {
        scene.play(2.0);
        did = Some(act()?);
    }
    let ended = scene
        .until_end(asked.wait)
        .ok_or("nothing ended the recording in that time")?;
    let after = take.began.elapsed().as_secs_f64();
    drop(scene);
    let (file, pictures, _) = kept_file(&ended)?;
    tally.check(
        ended.why == expected,
        &format!(
            "{name} (real{}) ends the recording, {after:.1} s in, and it is kept: {pictures} pictures of the {} handed over; \"{}\"",
            match &did {
                Some(did) => format!(": {did}"),
                None => String::new(),
            },
            ended.pictures,
            ended.why
        ),
    );
    whole(file, media, tally, name)?;
    Ok(())
}

fn lock(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    real(asked, media, tally, "a lock", Why::Locked, None)
}

fn sleep(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    real(asked, media, tally, "sleep", Why::Slept, None)
}

fn display_off(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    real(
        asked,
        media,
        tally,
        "the display switched off",
        Why::DisplayOff,
        None,
    )
}

/// Changes the size of the display the window is on, for a second and a half, and puts it
/// back: the way a game changes it, which Windows does not write down.
fn change_display() -> Result<String, String> {
    let area = Area::of(DesktopRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    })?;
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if !unsafe { GetMonitorInfoW(area.display, (&mut info as *mut MONITORINFOEXW).cast()) }
        .as_bool()
    {
        return Err("the display's name could not be read".to_string());
    }
    let device = PCWSTR(info.szDevice.as_ptr());
    let mode = || DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    let mut now = mode();
    if !unsafe { EnumDisplaySettingsW(device, ENUM_CURRENT_SETTINGS, &mut now) }.as_bool() {
        return Err("the display's present size could not be read".to_string());
    }
    // The largest other size the display has at the same rate and depth.
    let mut other: Option<DEVMODEW> = None;
    for n in 0.. {
        let mut one = mode();
        if !unsafe { EnumDisplaySettingsW(device, ENUM_DISPLAY_SETTINGS_MODE(n), &mut one) }
            .as_bool()
        {
            break;
        }
        let smaller = (one.dmPelsWidth, one.dmPelsHeight) != (now.dmPelsWidth, now.dmPelsHeight)
            && one.dmPelsWidth <= now.dmPelsWidth
            && one.dmPelsHeight <= now.dmPelsHeight
            && one.dmDisplayFrequency == now.dmDisplayFrequency
            && one.dmBitsPerPel == now.dmBitsPerPel;
        let larger_than_found = other.is_none_or(|found| {
            u64::from(one.dmPelsWidth) * u64::from(one.dmPelsHeight)
                > u64::from(found.dmPelsWidth) * u64::from(found.dmPelsHeight)
        });
        if smaller && larger_than_found {
            other = Some(one);
        }
    }
    let other = other.ok_or("the display has no other size to change to")?;
    let changed =
        unsafe { ChangeDisplaySettingsExW(device, Some(&other), None, CDS_FULLSCREEN, None) };
    if changed != DISP_CHANGE_SUCCESSFUL {
        return Err(format!(
            "the display did not change its size: {}",
            changed.0
        ));
    }
    let until = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < until {
        pump();
        std::thread::sleep(Duration::from_millis(5));
    }
    let back = unsafe { ChangeDisplaySettingsExW(device, None, None, CDS_TYPE(0), None) };
    if back != DISP_CHANGE_SUCCESSFUL {
        return Err(format!("the display was not put back: {}", back.0));
    }
    Ok(format!(
        "the display changed from {}x{} to {}x{} and back",
        now.dmPelsWidth, now.dmPelsHeight, other.dmPelsWidth, other.dmPelsHeight
    ))
}

fn display(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    real(
        asked,
        media,
        tally,
        "a changed display",
        Why::DisplayChanged,
        Some(&change_display),
    )
}

/// How loud a click is played, of full, and how long it lasts: longer than the ten
/// milliseconds a file's sound loses at its very start (S5.1). It is faint, so that a
/// person at the computer is not made to listen to it for ten minutes: the computer's sound
/// is recorded as it was made, and a faint click is found in it all the same.
const CLICK: f32 = 0.01;
const CLICK_MS: u32 = 20;

/// How loud it is played when the microphone has to hear it across the room.
const CLICK_FOR_THE_MICROPHONE: f32 = 0.9;

/// Plays silence through the default output, and a short click whenever it is asked for.
struct Clicker {
    stop: Arc<AtomicBool>,
    asked: Arc<AtomicU32>,
    thread: Option<std::thread::JoinHandle<Result<(), String>>>,
}

impl Clicker {
    fn start(loud: f32) -> Result<Clicker, String> {
        let (stop, asked) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicU32::new(0)),
        );
        let (started, wait) = std::sync::mpsc::channel();
        let (told, wanted) = (stop.clone(), asked.clone());
        let thread = std::thread::spawn(move || {
            let played = Clicker::play(loud, &told, &wanted, &started);
            if let Err(why) = &played {
                let _ = started.send(Err(why.clone()));
            }
            played
        });
        match wait.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(Clicker {
                stop,
                asked,
                thread: Some(thread),
            }),
            Ok(Err(why)) => Err(why),
            Err(_) => Err("the output did not start playing in five seconds".to_string()),
        }
    }

    fn click(&self) {
        self.asked.fetch_add(1, Ordering::SeqCst);
    }

    /// Stops playing, and says what stopped it earlier where something did: a click that
    /// was never played must not be taken for one the recorder lost.
    fn end(mut self) -> Result<(), String> {
        self.stop.store(true, Ordering::SeqCst);
        match self.thread.take().map(std::thread::JoinHandle::join) {
            Some(Ok(Err(why))) => Err(format!("the clicks stopped being played: {why}")),
            Some(Err(_)) => Err("the thread that plays the clicks fell over".to_string()),
            _ => Ok(()),
        }
    }

    fn play(
        loud: f32,
        stop: &AtomicBool,
        asked: &AtomicU32,
        started: &std::sync::mpsc::Sender<Result<(), String>>,
    ) -> Result<(), String> {
        let step = |what: &'static str| move |err: windows::core::Error| format!("{what}: {err}");
        let com = Com::start()?;
        let device = Device::usual(&com, Source::Computer).map_err(|err| err.to_string())?;
        let client: IAudioClient = device.activate().map_err(|err| err.to_string())?;
        unsafe {
            let own = client.GetMixFormat().map_err(step("the output's form"))?;
            let form = Form::of(own);
            let opened = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, own, None);
            CoTaskMemFree(Some(own as *const _));
            opened.map_err(step("the output opened"))?;
            if !matches!((form.float, form.bits), (true, 32) | (false, 16)) {
                return Err(format!(
                    "the output runs at {form}, which the click is not made in"
                ));
            }
            let render: IAudioRenderClient = client.GetService().map_err(step("the way in"))?;
            let room = client.GetBufferSize().map_err(step("the output's room"))?;
            client.Start().map_err(step("the output started"))?;
            let _ = started.send(Ok(()));
            // Never more than a fiftieth of a second ahead, so a click asked for is heard soon.
            let ahead = (form.rate / 50).min(room);
            let long = form.rate * CLICK_MS / 1000;
            let (mut done, mut left) = (0u32, 0u32);
            while !stop.load(Ordering::SeqCst) {
                let waiting = client.GetCurrentPadding().map_err(step("the room left"))?;
                if waiting < ahead {
                    let free = ahead - waiting;
                    let into = render.GetBuffer(free).map_err(step("room to play into"))?;
                    let bytes = std::slice::from_raw_parts_mut(into, free as usize * form.frame());
                    bytes.fill(0);
                    for one in bytes.chunks_exact_mut(form.frame()) {
                        if left == 0 && done != asked.load(Ordering::SeqCst) {
                            done = asked.load(Ordering::SeqCst);
                            left = long;
                        }
                        if left == 0 {
                            continue;
                        }
                        let turn = (long - left) as f32 * 1_000.0 / form.rate as f32;
                        let sample = (turn * std::f32::consts::TAU).cos() * loud;
                        left -= 1;
                        for channel in one.chunks_exact_mut(usize::from(form.bits / 8)) {
                            if form.float {
                                channel.copy_from_slice(&sample.to_le_bytes());
                            } else {
                                let short = (sample * f32::from(i16::MAX)) as i16;
                                channel.copy_from_slice(&short.to_le_bytes());
                            }
                        }
                    }
                    render
                        .ReleaseBuffer(free, 0)
                        .map_err(step("what was played"))?;
                }
                std::thread::sleep(Duration::from_millis(3));
            }
            let _ = client.Stop();
        }
        Ok(())
    }
}

impl Drop for Clicker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Where each run of something begins: the places where `is` turns true after having been
/// false for at least `apart` places.
fn onsets(count: usize, apart: usize, is: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut found = Vec::new();
    let mut since = apart;
    for n in 0..count {
        if is(n) {
            if since >= apart {
                found.push(n);
            }
            since = 0;
        } else {
            since += 1;
        }
    }
    found
}

/// A sound cut into steps of half a millisecond.
const STEP: usize = 24;
const STEPS_A_SECOND: f64 = 48_000.0 / STEP as f64;

/// What counts as loud in the computer's sound, of 32767, for a click played so loud: a
/// quarter of the click, which is recorded as it was made.
fn loud_from(click: f32) -> u16 {
    (click * 32_767.0 / 4.0).max(20.0) as u16
}

/// Where the computer's sound is loud.
fn loud_steps(sound: &[i16], from: u16) -> Vec<bool> {
    sound
        .chunks(STEP)
        .map(|step| step.iter().any(|sample| sample.unsigned_abs() > from))
        .collect()
}

/// Where a tone of a thousand a second stands out of a sound that holds a room as well: its
/// strength over five milliseconds, well above what is usual in this sound. None when the
/// tone does not stand out at all.
fn tone_steps(sound: &[i16]) -> Option<Vec<bool>> {
    const WINDOW: usize = 240;
    let turn = 2.0 * (std::f64::consts::TAU * 1_000.0 / 48_000.0).cos();
    let strengths: Vec<f64> = sound
        .windows(WINDOW)
        .step_by(STEP)
        .map(|window| {
            let (mut one, mut two) = (0.0f64, 0.0f64);
            for sample in window {
                let next = f64::from(*sample) + turn * one - two;
                two = one;
                one = next;
            }
            (one * one + two * two - turn * one * two).max(0.0).sqrt() / (WINDOW as f64 / 2.0)
        })
        .collect();
    if strengths.len() < 2_000 {
        return None;
    }
    let mut sorted = strengths.clone();
    sorted.sort_by(f64::total_cmp);
    // A click fills a fortieth of each second: the two-hundredth part from the top is a
    // click's strength, and the middle is the room's.
    let (usual, click) = (sorted[sorted.len() / 2], sorted[sorted.len() * 995 / 1000]);
    println!(
        "the tone in what the microphone heard: {usual:.1} of 32767 as a rule, {click:.1} in a click"
    );
    if click < 4.0 * usual || click < 20.0 {
        return None;
    }
    let over = usual + (click - usual) * 0.3;
    // A window is over the line once a third of it is in the click: seven steps in.
    Some(
        std::iter::repeat_n(false, WINDOW * 7 / 10 / STEP)
            .chain(strengths.iter().map(|strength| *strength > over))
            .collect(),
    )
}

/// What was found of one flash's click.
enum Heard {
    /// So many milliseconds from its flash: more than nothing is a click after its flash.
    Click(f64),
    /// Another sound was over it, so it cannot be told.
    Covered,
    /// Nothing sounded near the flash at all.
    Missing,
}

/// Looks for a flash's click within 450 ms of it: a short sound with fifty milliseconds of
/// quiet before it, and quiet again in the stretch `after` it, in steps. A sound that is
/// not so short is another sound of the computer's or the room's, and not a click.
fn click_near(loud: &[bool], flash: f64, after: (isize, isize)) -> Heard {
    let centre = flash * STEPS_A_SECOND;
    let reach = (0.45 * STEPS_A_SECOND) as isize;
    let before = (0.05 * STEPS_A_SECOND) as isize;
    let is = |step: isize| step >= 0 && loud.get(step as usize) == Some(&true);
    let mut any = false;
    for step in centre as isize - reach..centre as isize + reach {
        if !is(step) {
            continue;
        }
        any = true;
        if (step - before..step).all(|at| !is(at))
            && (step + after.0..step + after.1).all(|at| !is(at))
        {
            return Heard::Click((step as f64 - centre) * 1000.0 / STEPS_A_SECOND);
        }
    }
    if any {
        Heard::Covered
    } else {
        Heard::Missing
    }
}

/// The flash and the click (S5.8): the window flashes white at every second and a click is
/// played at the same instant; one sound is recorded with the picture, and in the file
/// every click is held against its flash. The first thirty seconds nothing is played. With
/// the computer's sound the click is recorded as it was made; with the microphone it comes
/// through the air, so the clock that is judged is the microphone's.
fn flash_and_click(
    asked: &Asked,
    media: &Media,
    tally: &mut Tally,
    name: &str,
    by: Source,
    faults: Faults,
    correcting: bool,
) -> Result<(), String> {
    let folder = asked.folder.join(name);
    let fast = faults.fast_card.is_some();
    let loud = match (asked.loud > 0.0, by) {
        (true, _) => asked.loud as f32,
        (false, Source::Microphone) => CLICK_FOR_THE_MICROPHONE,
        (false, Source::Computer) => CLICK,
    };
    let mut scene = Scene::open()?;
    fresh(&folder)?;
    engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.clone(),
            pointer: false,
            sounds: Sounds {
                microphone: by == Source::Microphone,
                computer: by == Source::Computer,
            },
            faults,
        })
        .map_err(|refused| refused.to_string())?;
    scene.play(0.5);
    engine().begin()?;
    let began = Instant::now();
    // Thirty seconds with nothing played by this check.
    scene.play(30.0);
    scene.clicker = Some(Clicker::start(loud)?);
    let total = asked.click_minutes * 60.0;
    if let Some(ended) = scene.until_end(total) {
        if let Ok((file, _, _)) = kept_file(&ended) {
            let _ = std::fs::remove_file(file);
        }
        return Err(format!("the recording ended by itself: {}", ended.why));
    }
    let played = scene.clicker.take().map_or(Ok(()), Clicker::end);
    let clock = began.elapsed().as_secs_f64();
    let stopped = engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(120))
        .ok_or("the recording never ended")?;
    let (untouched, covered) = (scene.untouched, scene.saver);
    drop(scene);
    let (file, pictures, bytes) = kept_file(&ended)?;
    println!(
        "recorded {clock:.1} s, {pictures} pictures, {:.1} MB; Stop answered in {:.0} ms; the clicks played at {loud} of full",
        bytes as f64 / 1e6,
        stopped.inside.as_secs_f64() * 1000.0
    );
    println!(
        "nobody touched the computer for {untouched:.0} s at the longest; Windows starts a screen saver after {} s without a touch, where one is switched on; one was {} on the screen",
        saver::wait().map_or("?".to_string(), |wait| wait.to_string()),
        if covered { "seen" } else { "never seen" }
    );
    said_of_the_sound(&ended);
    let anew = ended
        .report
        .sound
        .iter()
        .find(|heard| heard.source == by)
        .map_or(0, |heard| heard.laid.anchored.len());
    let judged = if let Err(why) = played {
        Err(why)
    } else if covered {
        Err("a screen saver came on the screen during the run: the file shows it, and nothing is judged".to_string())
    } else {
        clicks_with_flashes(file, media, tally, by, loud, correcting)
    };
    if judged.is_ok() && fast && correcting {
        tally.check(
            anew >= 1,
            &format!(
                "and a card that runs 500 parts in a million fast was laid anew as it parted from its stamps: {anew} times"
            ),
        );
    }
    // The file holds what was played and, with the microphone, the room: it is let go once
    // judged, whatever the judgement.
    let _ = std::fs::remove_file(file);
    judged
}

/// What each source did through a recording, in a line.
fn said_of_the_sound(ended: &Ended) {
    for heard in &ended.report.sound {
        println!(
            "{}: {} at the end; {} packets, opened {} times, {} stamped anew, deaf {} times, the volume undone {:?}{}; laid {:.2} s; laid anew {} times: {:?}; {} gaps; {} samples too late; its stamps at the furthest {:.1} ms from its count",
            heard.source,
            heard.state,
            heard.listened.packets,
            heard.listened.opened,
            heard.listened.restamped,
            heard.listened.deaf,
            heard.listened.undone,
            match &heard.listened.said {
                Some(said) => format!("; it said: {said}"),
                None => String::new(),
            },
            heard.laid.samples as f64 / 48_000.0,
            heard.laid.anchored.len(),
            heard.laid.anchored,
            heard.laid.gaps,
            heard.laid.late,
            heard.laid.furthest as f64 / 48.0
        );
    }
}

/// Every click in a file held against its flash.
fn clicks_with_flashes(
    file: &Path,
    media: &Media,
    tally: &mut Tally,
    by: Source,
    played: f32,
    correcting: bool,
) -> Result<(), String> {
    // The flashes, by the file's pictures.
    let shape = Shape::of(SIZE.0, SIZE.1);
    let truth = Truth::of(SIZE, (shape.width, shape.height)).ok_or("a picture to judge by")?;
    let reader = Reader::open(media, file)?;
    let mut white = Vec::new();
    while let Some(picture) = reader.picture()? {
        white.push(truth.flash(&picture.held));
    }
    drop(reader);
    let flashes: Vec<f64> = onsets(white.len(), 5, |n| white[n])
        .into_iter()
        .map(|n| n as f64 / COUNTS)
        .collect();
    // The clicks, by the file's sound: each flash's own, looked for near it. A click lasts a
    // fiftieth of a second, and in a room it rings on a little.
    let (_, left) = Reader::open(media, file)?.sound()?;
    let (loud, after) = match by {
        Source::Computer => (loud_steps(&left, loud_from(played)), (60, 160)),
        Source::Microphone => (
            tone_steps(&left).ok_or(
                "the clicks do not stand out of what the microphone heard: the speakers are too quiet for it, or the sound goes to headphones",
            )?,
            (300, 400),
        ),
    };
    let owed: Vec<f64> = flashes
        .iter()
        .copied()
        .filter(|flash| *flash > 31.5)
        .collect();
    let (mut offsets, mut covered, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    for flash in &owed {
        match click_near(&loud, *flash, after) {
            Heard::Click(off) => offsets.push(off),
            Heard::Covered => covered.push(format!("{flash:.1}")),
            Heard::Missing => missing.push(format!("{flash:.1}")),
        }
    }
    let quiet = loud[..loud.len().min((30.0 * STEPS_A_SECOND) as usize)]
        .iter()
        .filter(|loud| **loud)
        .count();
    println!(
        "in the file: {} flashes, {} of them after the thirty seconds in which this check played nothing; in those thirty seconds the sound is loud for {:.0} ms",
        flashes.len(),
        owed.len(),
        quiet as f64 * 1000.0 / STEPS_A_SECOND
    );
    if !covered.is_empty() {
        println!(
            "another sound was over the click of {} flashes, which are not judged: at {} s",
            covered.len(),
            covered.join(", ")
        );
    }
    if !missing.is_empty() {
        println!(
            "no sound at all near {} flashes: at {} s",
            missing.len(),
            missing.join(", ")
        );
    }
    if offsets.len() < 10 {
        return Err(format!(
            "of {} flashes only {} have a click that can be told",
            owed.len(),
            offsets.len()
        ));
    }
    let (least, most) = offsets
        .iter()
        .fold((f64::MAX, f64::MIN), |(least, most), off| {
            (least.min(*off), most.max(*off))
        });
    let mean = offsets.iter().sum::<f64>() / offsets.len() as f64;
    let over_the_run = slope(&offsets) * offsets.len() as f64;
    // One picture of the file, the corrector's threshold, and the player's own unevenness.
    let allowed = 1000.0 / COUNTS + 30.0 + 25.0;
    tally.check(
        missing.is_empty()
            && covered.len() * 100 <= owed.len() * 3
            && most - least <= allowed
            && over_the_run.abs() <= 40.0,
        &format!(
            "by {by}, every click is with its flash from the first to the last: of {} flashes {} have their click, {} had another sound over it and {} have none; a click comes {mean:+.1} ms from its flash in the middle, {least:+.1} at the least and {most:+.1} at the most, {:.1} ms between them where {allowed:.0} are allowed; by the line that fits them the two part by {over_the_run:+.1} ms over the run{}",
            owed.len(),
            offsets.len(),
            covered.len(),
            missing.len(),
            most - least,
            if correcting { "" } else { ", with nothing laid anew" }
        ),
    );
    Ok(())
}

fn clicks(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    flash_and_click(
        asked,
        media,
        tally,
        "clicks",
        Source::Computer,
        Faults::default(),
        true,
    )
}

/// The same run judged by the microphone: the computer's sound is not recorded, and the
/// clicks reach the file through the air.
fn clicks_mic(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    flash_and_click(
        asked,
        media,
        tally,
        "clicks-mic",
        Source::Microphone,
        Faults::default(),
        true,
    )
}

/// The corrector's proof: the computer's sound hands over one sample in two thousand too
/// many, as a card 500 parts in a million fast would. With `--broken nocorrect` nothing is
/// laid anew, and the same run has to fail.
fn fast(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let correcting = !asked.broken("nocorrect");
    flash_and_click(
        asked,
        media,
        tally,
        "fast",
        Source::Computer,
        Faults {
            fast_card: Some((Source::Computer, 2_000)),
            not_correcting: !correcting,
            ..Faults::default()
        },
        correcting,
    )
}

/// The first words (S5.8): a click is played at the instant of the release while the first
/// frame is withheld for two seconds, and it has to be in the file at its start. With
/// `--broken waits` what was heard before the first frame is let go, and the same run has
/// to fail.
fn words(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let folder = asked.folder.join("words");
    let loud = if asked.loud > 0.0 {
        asked.loud as f32
    } else {
        CLICK
    };
    let mut scene = Scene::open()?;
    // The output is already playing, silence, so the click is not kept waiting for it.
    let clicker = Clicker::start(loud)?;
    fresh(&folder)?;
    engine()
        .prepare(Wanted {
            rect: scene.rect,
            folder: folder.clone(),
            pointer: false,
            sounds: Sounds {
                microphone: false,
                computer: true,
            },
            faults: Faults {
                withhold: Some(2.0),
                sound_waits_for_the_picture: asked.broken("waits"),
                ..Faults::default()
            },
        })
        .map_err(|refused| refused.to_string())?;
    scene.play(1.0);
    engine().begin()?;
    clicker.click();
    scene.play(4.0);
    engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    let played = clicker.end();
    drop(scene);
    said_of_the_sound(&ended);
    let (file, pictures, _) = kept_file(&ended)?;
    let (_, left) = Reader::open(media, file)?.sound()?;
    let loudest = left
        .iter()
        .enumerate()
        .max_by_key(|(_, sample)| sample.unsigned_abs())
        .map_or((0, 0), |(n, sample)| (n, sample.unsigned_abs()));
    println!(
        "the file's sound is loudest {:.1} ms in: {} of 32767",
        loudest.0 as f64 / 48.0,
        loudest.1
    );
    let found: Vec<f64> = onsets(left.len(), 4_800, |n| {
        left[n].unsigned_abs() > loud_from(loud)
    })
    .into_iter()
    .map(|n| n as f64 / 48.0)
    .collect();
    let _ = std::fs::remove_file(file);
    played?;
    tally.check(
        found.first().is_some_and(|at| *at < 150.0),
        &format!(
            "a click played at the instant of the release, two seconds before the first frame came, is in the file at its start: {} in {:.2} s of sound and {pictures} pictures{}",
            match found.first() {
                Some(at) => format!(
                    "the file's first sound begins {at:.1} ms in, one of {} found",
                    found.len()
                ),
                None => "no sound is in the file".to_string(),
            },
            left.len() as f64 / 48_000.0,
            if asked.broken("waits") {
                ", with what was heard before the first frame let go"
            } else {
                ""
            }
        ),
    );
    Ok(())
}

/// Puts the screen saver back if a part of this check leaves by a way that did not.
struct SaverBack;

impl Drop for SaverBack {
    fn drop(&mut self) {
        if saver::chosen() && !saver::on() {
            saver::switch(true);
        }
    }
}

/// The screen saver (C30): from the release to the end Windows would start none, and after
/// the end it would again; a recording program killed in the middle leaves it off, and the
/// next start puts it back; and where none would start anyway, the recorder switches
/// nothing.
fn saver_held(asked: &Asked, _media: &Media, tally: &mut Tally) -> Result<(), String> {
    if !saver::on() {
        return Err(
            "Windows would start no screen saver as it stands: none is chosen on this computer, or something else holds it off, so there is nothing to judge"
                .to_string(),
        );
    }
    let _back = SaverBack;
    let wait = saver::wait().map_or("?".to_string(), |wait| wait.to_string());
    // One recording, from the release to the end.
    let folder = asked.folder.join("saver");
    let mut scene = Scene::open()?;
    start(&mut scene, &folder, Faults::default())?;
    scene.play(1.0);
    let (during, note) = (saver::on(), folder.join(saver::NOTE).exists());
    // What the person chose in Windows is not written to: it still reads as chosen.
    let chosen = saver::chosen();
    engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    drop(scene);
    let (after, left) = (saver::on(), folder.join(saver::NOTE).exists());
    tally.check(
        !during && note && chosen && ended.report.saver && after && !left,
        &format!(
            "from the release to the end Windows would start no screen saver, and after the end it would again: while recording it was switched on: {during}, the recording's note was there: {note}, and what was chosen in Windows still read as on: {chosen}; after the end it was switched on: {after}, and the note was there: {left}; Windows waits {wait} s without a touch"
        ),
    );
    // A recording program ended in the middle, as a crash would end it.
    let folder = asked.folder.join("saver-killed");
    fresh(&folder)?;
    let name = folder.display().to_string();
    let mut child = again(&["--video-engine-child", &name])?;
    let mut said = BufReader::new(child.stdout.take().ok_or("its output")?);
    let mut line = String::new();
    while line.trim() != "recording" {
        line.clear();
        if said.read_line(&mut line).map_err(|err| err.to_string())? == 0 {
            return Err("the recording program ended before it began".to_string());
        }
    }
    std::thread::sleep(Duration::from_secs(2));
    let during = saver::on();
    child.kill().map_err(|err| format!("ending it: {err}"))?;
    let _ = child.wait();
    let (dead, note) = (saver::on(), folder.join(saver::NOTE).exists());
    let found = recover(&folder)?;
    let (back, left) = (saver::on(), folder.join(saver::NOTE).exists());
    tally.check(
        !during && !dead && note && matches!(found, Recovered::Kept { .. }) && back && !left,
        &format!(
            "a recording program ended in the middle (real: the program was killed) leaves the screen saver off, and the next start puts it back: while recording it was switched on: {during}; after the program was gone: {dead}, with its note there: {note}; after the next start: {back}, with the note there: {left}"
        ),
    );
    // Where none would start anyway, nothing is switched: this check switches it off itself.
    if !saver::switch(false) {
        return Err("the screen saver could not be switched off by this check".to_string());
    }
    let folder = asked.folder.join("saver-none");
    let mut scene = Scene::open()?;
    start(&mut scene, &folder, Faults::default())?;
    scene.play(1.0);
    let note = folder.join(saver::NOTE).exists();
    engine().stop();
    let ended = engine()
        .next_end(Duration::from_secs(30))
        .ok_or("the recording never ended")?;
    drop(scene);
    let after = saver::on();
    saver::switch(true);
    tally.check(
        !note && !ended.report.saver && !after,
        &format!(
            "where no screen saver would start anyway, the recorder switches nothing and leaves it so: its note was there: {note}; after the end the screen saver was switched on: {after}; this check then put it back: {}",
            saver::on()
        ),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_through_steady_memory_is_flat_and_through_a_leak_is_its_megabytes_a_step() {
        assert!(slope(&[80.0, 81.0, 79.0, 80.0, 81.0, 79.0]).abs() < 0.2);
        let leak: Vec<f64> = (0..26).map(|n| 80.0 + 2.0 * f64::from(n)).collect();
        assert!((slope(&leak) - 2.0).abs() < 1e-9);
        assert_eq!(slope(&[5.0]), 0.0);
    }
}
