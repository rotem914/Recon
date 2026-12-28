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
//! puts it back. `--broken held|nocut` puts a fault in, to see the checks notice.
//!
//! The failures are named as what they are. Real: what Windows itself did. Put in on
//! purpose: a flag stood in for the card, the encoder or the disk. By a message: the
//! recorder's own window was sent what Windows sends.

use std::io::{BufRead, BufReader};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsW, GetMonitorInfoW, CDS_FULLSCREEN, CDS_TYPE,
    DEVMODEW, DISP_CHANGE_SUCCESSFUL, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE,
    MONITORINFOEXW,
};
use windows::Win32::System::Power::{CallNtPowerInformation, SystemExecutionState};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SendMessageTimeoutW, SetCursorPos, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE,
    SMTO_NORMAL, WM_DISPLAYCHANGE, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE,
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
use super::sound::Source;
use super::synthetic::Synthetic;
use super::watch;
use crate::capture::coords::DesktopRect;

/// Where the window stands from its display's corner, on odd places, and how large it is.
const PLACE: (i32, i32) = (241, 203);
const SIZE: (u32, u32) = (960, 540);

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
            wait: number("--wait", 180.0),
        }
    }

    fn broken(&self, how: &str) -> bool {
        self.broken.as_deref() == Some(how)
    }
}

type Part = fn(&Asked, &Media, &mut Tally) -> Result<(), String>;

/// The parts that run by themselves, and after them those that are asked for by name.
const PARTS: [(&str, Part, bool); 19] = [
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
struct Scene {
    window: Marker,
    source: Synthetic,
    rect: DesktopRect,
    shown: Instant,
    painted: u32,
    _back: Option<PointerBack>,
}

impl Scene {
    fn open() -> Result<Scene, String> {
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
        let rect = DesktopRect {
            x: corner.x + PLACE.0,
            y: corner.y + PLACE.1,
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
            let _ = unsafe { SetCursorPos(rect.x - 60, rect.y - 60) };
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
    fn play(&mut self, seconds: f64) {
        self.play_until(seconds, || false);
    }

    /// Keeps the window counting until `done` says so, or for so long at the most. Says
    /// whether it was done.
    fn play_until(&mut self, seconds: f64, mut done: impl FnMut() -> bool) -> bool {
        let until = Instant::now() + Duration::from_secs_f64(seconds);
        while Instant::now() < until {
            let number = self.number();
            if number != self.painted {
                self.painted = number;
                self.window.paint(self.source.frame(number));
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
    while let Some(picture) = reader.picture()? {
        read.push(truth.number(&picture.held));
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
    let back = numbers.windows(2).filter(|pair| pair[1] < pair[0]).count();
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
            "{what}: no picture goes back ({back}), and each begins where the one before ended, a thirtieth of a second on ({uneven} do not)"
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
        "{} pictures drawn anew and {} handed over again; the latest {:.1} ms after its tick; a picture took {:.1} ms at the most to convert and hand over; the writer was {} pictures and {} bytes behind at the most; the file put on the disk {} times, {:.1} ms at the longest{}; closed in {:.0} ms and kept in {:.0} ms",
        report.converted,
        report.again,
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
                whole(file, media, tally, &format!("recording {n} of thirty"))?;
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
