//! The recorder: start, pause, resume and stop, the pacer and its clock, and the one way down
//! (the plan's 3.2, 3.4 and 3.6; step S5.7). Host only, and so far behind flags: no surface
//! asks it for anything before S5.9.
//!
//! One thread records, for as long as the process lives. It is made ready while the area is
//! still being marked, and the recording's clock starts at the release: from then on a timer
//! hands the encoder the screen's newest picture thirty times a second, or the one before
//! again. The file is a working file in fragments, put on the disk every two seconds, and at
//! the end it is closed first and kept second, the capture let go only after it.
//!
//! Every way a recording ends goes through `end`: Stop, Quit, Windows shutting down, a lock,
//! a changed display, sleep, a display switched off, a closed capture, a lost card, a dead
//! encoder, a disk nearly full, a display that delivers no frames. Stop always answers: when
//! the file does not close inside its limit, the caller is told so and the working file is
//! left for the next start (`recover`).
//!
//! The sound is listened to on threads of its own (`listen.rs`) and put together here, a
//! tenth of a second behind the clock, by `mix.rs`: what the sources gave, or silence. Sound
//! is kept from the release, before the first picture has come, and both tracks end
//! together.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::MediaFoundation::IMFSample;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
};

use super::colour::Nv12;
use super::frames::{now, Area, Border, BorderSaid, Frames, Options};
use super::kept::{Kept, Working};
use super::listen::{place, Ears, Hearing, Listened, Sounds};
use super::media::Media;
use super::mix::{self, Clock, Laid, Mixer, Said};
use super::path::{Card, Closing, Container, Converter, Encoder, Shape, Writer, STEPS};
use super::saver;
use super::sound::Source;
use super::watch;
use crate::capture::coords::DesktopRect;

/// Windows' clock counts in ten-millionths of a second.
const SECOND: i64 = 10_000_000;

/// How long Stop waits for the file to close before it answers without it (3.6).
pub const LIMIT: Duration = Duration::from_secs(5);

/// The same when Windows is shutting down, which gives a program about five seconds in all.
pub const LIMIT_SHUTTING_DOWN: Duration = Duration::from_secs(3);

/// How long the first frame may take before the display is said to deliver none (3.4).
const NO_FRAMES: i64 = 3 * SECOND;

/// How much of a recording's end is taken off when a lock ended it, in seconds: the notice
/// of a lock comes after the lock (3.2).
const CUT_BACK: f64 = 0.5;

/// A recorder that finds its clock this far past the picture it owes was not running: the
/// computer slept with no notice, or the program was held. The recording ends there, and
/// the stretch is not filled with one picture.
const STOOD_STILL: i64 = 5 * SECOND;

/// How often Windows is told to put the working file on the disk.
const FLUSH_EVERY: Duration = Duration::from_secs(2);

/// What has to stay free on the disk beyond a second copy of the recording itself, which
/// keeping it takes: room to close the file, and for whatever else writes meanwhile.
pub const RESERVE: u64 = 512 << 20;

/// The recording's three names inside its document's folder (3.6).
pub const WORKING: &str = "recording.part.mp4";
pub const UNFINISHED: &str = "recording.tmp.mp4";
pub const KEPT: &str = "recording.mp4";
/// Beside a working file whose end is not to be trusted: where it is cut, in the file's own
/// time. Written before the file is closed, so a recovery at a later start cuts there too.
const CUT: &str = "recording.cut";

/// Why a recording ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    Stopped,
    Quit,
    ShuttingDown,
    Locked,
    DisplayChanged,
    Slept,
    DisplayOff,
    CaptureClosed,
    NoFrames,
    StoodStill(f64),
    Card(String),
    Encoder(String),
    DiskFull,
}

impl std::fmt::Display for Why {
    /// The words a person would read. Provisional: no surface shows them before S5.11.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Why::Stopped => write!(f, "The recording was stopped."),
            Why::Quit => write!(f, "Recon was quit, and the recording was stopped first."),
            Why::ShuttingDown => write!(
                f,
                "Windows was shutting down, so the recording ended. It is brought back the \
                 next time Recon starts."
            ),
            Why::Locked => write!(f, "The computer was locked, so the recording ended there."),
            Why::DisplayChanged => write!(f, "The screens changed, so the recording ended there."),
            Why::Slept => write!(f, "The computer went to sleep, so the recording ended."),
            Why::DisplayOff => write!(f, "The screen was switched off, so the recording ended."),
            Why::CaptureClosed => write!(
                f,
                "Windows stopped handing over the screen, so the recording ended."
            ),
            Why::NoFrames => write!(
                f,
                "This screen is delivering no pictures, so nothing was recorded. It happens \
                 in a remote session or a virtual machine."
            ),
            Why::StoodStill(seconds) => write!(
                f,
                "The computer stood still for {seconds:.0} seconds, so the recording ended \
                 before that."
            ),
            Why::Card(_) => write!(
                f,
                "The graphics card stopped answering, so the recording ended."
            ),
            Why::Encoder(_) => write!(f, "Windows' video encoder failed, so the recording ended."),
            Why::DiskFull => write!(
                f,
                "The disk is nearly full, so the recording ended while there was still room \
                 to keep it."
            ),
        }
    }
}

/// Why a recording could not be made ready.
#[derive(Clone, Debug, PartialEq)]
pub enum Refused {
    /// Windows' media parts are not to be had: the words are `media::Unavailable`'s.
    Unavailable(String),
    /// Windows refuses the screen to this program.
    Privacy,
    /// A recording is already being made, or its end is still being waited for.
    Busy(&'static str),
    /// Too little room on the disk to begin.
    Disk,
    Other(String),
}

impl std::fmt::Display for Refused {
    /// The words a person would read. Provisional: no surface shows them before S5.11.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Unavailable(words) => write!(f, "{words}"),
            Refused::Privacy => write!(
                f,
                "Windows is not letting Recon record the screen. In Windows' Settings, under \
                 Privacy, allow it under Screenshots and video recording; on a computer from \
                 work, the company may have switched it off."
            ),
            Refused::Busy(why) => write!(f, "{why}"),
            Refused::Disk => write!(
                f,
                "The disk is too full to record. Make some room and try again."
            ),
            Refused::Other(why) => write!(f, "The recording could not start: {why}"),
        }
    }
}

/// Windows' "access denied", which creating the capture answers with when Settings or a
/// company's policy refuses the screen (3.2).
fn refusal(why: String) -> Refused {
    if why.contains("0x80070005") {
        Refused::Privacy
    } else {
        Refused::Other(why)
    }
}

/// What a check may put in on purpose. All of it off in a recording a person makes.
#[derive(Clone, Debug, Default)]
pub struct Faults {
    /// Frames let go unseen for so many seconds from the release; endless for none at all.
    pub withhold: Option<f64>,
    /// So many seconds into the recording, Windows is taken to have closed the capture.
    pub capture_closes: Option<f64>,
    /// The card is taken to be lost.
    pub card_lost: Option<f64>,
    /// The encoder is taken to refuse a picture.
    pub encoder_dies: Option<f64>,
    /// The writer takes so many seconds over one picture: (when, for how long).
    pub writer_blocks: Option<(f64, f64)>,
    /// The disk's floor stands so many bytes above what is free when the recording begins.
    pub floor_above_free: Option<u64>,
    /// How the file is closed at the end.
    pub closing: Option<Closing>,
    /// A lock's last moments are left in the file.
    pub no_cut: bool,
    /// What was heard before the first frame came is let go.
    pub sound_waits_for_the_picture: bool,
    /// One source hands over one sample in so many twice, as a card that runs fast would.
    pub fast_card: Option<(Source, u32)>,
    /// A source whose stamps and count have parted is left as it is.
    pub not_correcting: bool,
}

/// A recording to make ready.
#[derive(Clone, Debug)]
pub struct Wanted {
    /// The area, on the desktop. It lies inside one display.
    pub rect: DesktopRect,
    /// The document's own folder, where the three files of 3.6 live.
    pub folder: PathBuf,
    pub pointer: bool,
    /// Which sounds are listened to. With neither, the sound's track is silence.
    pub sounds: Sounds,
    pub faults: Faults,
}

/// A recording made ready.
#[derive(Clone, Debug)]
pub struct Ready {
    pub shape: Shape,
    pub card: String,
    /// What Windows put on the pictures' way, the encoder among them.
    pub transforms: Vec<String>,
    pub border: BorderSaid,
    pub took: Duration,
}

/// What Stop answers with, inside its limit.
#[derive(Clone, Debug)]
pub struct Stopped {
    /// Whether the file closed, and if not, why.
    pub closed: Result<(), String>,
    /// How long the answer took.
    pub inside: Duration,
    pub pictures: u32,
}

/// What became of the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Under its lasting name, whole.
    Kept {
        file: PathBuf,
        pictures: usize,
        bytes: u64,
    },
    /// The working file is left as it is, for the next start to recover.
    Left { working: PathBuf, why: String },
    /// Nothing whole was recorded, and nothing is left.
    Nothing,
}

/// What the recorder measured of itself, for the checks and for a log.
#[derive(Clone, Debug, Default)]
pub struct Report {
    /// Pictures converted anew, and those handed over again since no frame had come.
    pub converted: u32,
    pub again: u32,
    /// The latest a picture was handed over after its tick, in milliseconds.
    pub latest: f64,
    /// The longest a picture took to convert and hand over.
    pub longest: f64,
    /// The most the writer was behind: pictures, and bytes waiting.
    pub behind: (u64, u32),
    /// How often the working file was put on the disk, and the longest that took.
    pub flushes: u32,
    pub slowest_flush: f64,
    /// Whether the file's second handle could not be had or used.
    pub flushing: Option<String>,
    /// What the recorder's thread was asking Windows to keep awake until the end, as Windows
    /// hands it back when the request is withdrawn: 1 the computer, 2 the display.
    pub awake: u32,
    /// Frames that came saying a moment no later than one before them.
    pub back: u32,
    /// Whether this recording was the one holding the screen saver off (C30).
    pub saver: bool,
    /// Each source that was listened to.
    pub sound: Vec<Sounded>,
}

/// What became of one source in a recording.
#[derive(Clone, Debug)]
pub struct Sounded {
    pub source: Source,
    /// What it was doing when the recording ended.
    pub state: Hearing,
    pub laid: Laid,
    pub listened: Listened,
}

/// A recording that is over.
#[derive(Clone, Debug)]
pub struct Ended {
    pub why: Why,
    pub outcome: Outcome,
    /// Pictures handed to the encoder, and how long they run on the recording's own clock.
    pub pictures: u32,
    pub seconds: f64,
    /// Seconds from the end's moment to the file closed, and from there to the file kept.
    pub closing: f64,
    pub keeping: f64,
    pub report: Report,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum State {
    Idle,
    Ready,
    Recording,
    Paused,
    Ending,
}

/// Whether the recorder or the caller had the last word on an end.
#[derive(Clone, Copy, PartialEq)]
enum Verdict {
    Open,
    /// The caller stopped waiting: the working file is left, and the caller has said so.
    GivenUp,
}

/// What the recorder's thread and whoever asks it both see.
struct Common {
    state: AtomicU8,
    verdict: Mutex<Verdict>,
    /// The present recording's flag: set, nothing more is taken from the screen.
    over: Mutex<Option<Arc<AtomicBool>>>,
    working: Mutex<Option<PathBuf>>,
    pictures: AtomicU32,
    /// What each source is doing and how loud its last packet was, for whoever shows it
    /// (S5.11: the bar): `Hearing` as a number, and an f32's bits.
    hearing: [AtomicU8; 2],
    levels: [AtomicU32; 2],
}

impl Common {
    fn set(&self, state: State) {
        self.state.store(state as u8, Ordering::SeqCst);
    }

    fn state(&self) -> State {
        match self.state.load(Ordering::SeqCst) {
            1 => State::Ready,
            2 => State::Recording,
            3 => State::Paused,
            4 => State::Ending,
            _ => State::Idle,
        }
    }

    fn given_up(&self) -> bool {
        self.verdict
            .lock()
            .is_ok_and(|verdict| *verdict == Verdict::GivenUp)
    }
}

enum Ask {
    Prepare(Box<Wanted>, Sender<Result<Ready, Refused>>),
    Begin(Sender<Result<(), String>>),
    Cancel(Sender<Result<(), String>>),
    Pause(Sender<Result<(), String>>),
    Resume(Sender<Result<(), String>>),
    /// Which sources are listened to from now on.
    Sounds(Sounds, Sender<Result<(), String>>),
    Stop(Why, Sender<Stopped>),
    /// A recording ended by what happened to the computer, with nobody waiting for an answer.
    Down(Why),
}

/// The recorder, one for the process.
pub struct Engine {
    asks: Sender<Ask>,
    ends: Mutex<Receiver<Ended>>,
    ends_in: Sender<Ended>,
    common: Arc<Common>,
}

/// The process' recorder, its thread started the first time it is asked for.
pub fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let (asks, asked) = channel();
        let (ends_in, ends) = channel();
        let common = Arc::new(Common {
            state: AtomicU8::new(State::Idle as u8),
            verdict: Mutex::new(Verdict::Open),
            over: Mutex::new(None),
            working: Mutex::new(None),
            pictures: AtomicU32::new(0),
            hearing: [AtomicU8::new(0), AtomicU8::new(0)],
            levels: [AtomicU32::new(0), AtomicU32::new(0)],
        });
        {
            let (common, ends_in, asks) = (common.clone(), ends_in.clone(), asks.clone());
            std::thread::Builder::new()
                .name("recon-recorder".to_string())
                .spawn(move || recorder(asked, asks, common, ends_in))
                .expect("a thread for the recorder");
        }
        watch::start();
        Engine {
            asks,
            ends: Mutex::new(ends),
            ends_in,
            common,
        }
    })
}

impl Engine {
    pub fn state(&self) -> State {
        self.common.state()
    }

    /// Asks the recorder's thread and waits for its answer, never past Stop's own limit.
    fn ask<T>(&self, ask: impl FnOnce(Sender<T>) -> Ask, unanswered: T) -> T {
        self.ask_within(LIMIT, ask, unanswered)
    }

    fn ask_within<T>(
        &self,
        wait: Duration,
        ask: impl FnOnce(Sender<T>) -> Ask,
        unanswered: T,
    ) -> T {
        let (reply, answer) = channel();
        if self.asks.send(ask(reply)).is_err() {
            return unanswered;
        }
        answer.recv_timeout(wait).unwrap_or(unanswered)
    }

    /// Makes a recording ready: the capture started, the encoder found, the working file
    /// open. Called while the area is still being marked, so that the release finds it done.
    pub fn prepare(&self, wanted: Wanted) -> Result<Ready, Refused> {
        if self.common.given_up() {
            return Err(Refused::Busy(
                "The last recording is still being closed. Try again in a moment.",
            ));
        }
        // Finding an encoder can take a card a while the first time it is asked.
        self.ask_within(
            Duration::from_secs(30),
            |reply| Ask::Prepare(Box::new(wanted), reply),
            Err(Refused::Busy("The recorder did not answer.")),
        )
    }

    /// The release: the recording's clock starts now.
    pub fn begin(&self) -> Result<(), String> {
        self.ask(Ask::Begin, Err("the recorder did not answer".to_string()))
    }

    /// A selection given up: what was made ready is let go and nothing is kept.
    pub fn cancel(&self) -> Result<(), String> {
        self.ask(Ask::Cancel, Err("the recorder did not answer".to_string()))
    }

    pub fn pause(&self) -> Result<(), String> {
        self.ask(Ask::Pause, Err("the recorder did not answer".to_string()))
    }

    pub fn resume(&self) -> Result<(), String> {
        self.ask(Ask::Resume, Err("the recorder did not answer".to_string()))
    }

    /// A sound switched on or off while a recording is made ready, runs or is paused
    /// (S5.11). A source switched off is not listened to at all from then on, and lies in
    /// the file as silence; switched on, it joins from that moment.
    pub fn sounds(&self, sounds: Sounds) -> Result<(), String> {
        self.ask(
            |reply| Ask::Sounds(sounds, reply),
            Err("the recorder did not answer".to_string()),
        )
    }

    /// What each source is doing now and how loud it last was, of 1: the microphone, then
    /// the computer's sound.
    pub fn heard(&self) -> [(Hearing, f32); 2] {
        [0, 1].map(|n| {
            (
                Hearing::of(self.common.hearing[n].load(Ordering::SeqCst)),
                f32::from_bits(self.common.levels[n].load(Ordering::SeqCst)),
            )
        })
    }

    /// How many pictures the recording holds so far: its length, a thirtieth of a second
    /// each, which stands still through a pause.
    pub fn pictures(&self) -> u32 {
        self.common.pictures.load(Ordering::SeqCst)
    }

    /// Stop. It answers inside `LIMIT` whatever the writer does; what became of the file
    /// follows in `next_end`.
    pub fn stop(&self) -> Stopped {
        self.stop_as(Why::Stopped, LIMIT)
    }

    /// Quit from the tray: a full Stop first, the file kept before this returns.
    pub fn quit(&self) -> Option<Ended> {
        if !matches!(self.state(), State::Recording | State::Paused) {
            return None;
        }
        self.stop_as(Why::Quit, LIMIT);
        self.next_end(Duration::from_secs(120))
    }

    pub fn stop_as(&self, why: Why, limit: Duration) -> Stopped {
        let since = Instant::now();
        let (reply, answer) = channel();
        let unasked = |why: &str| Stopped {
            closed: Err(why.to_string()),
            inside: since.elapsed(),
            pictures: 0,
        };
        if self.asks.send(Ask::Stop(why.clone(), reply)).is_err() {
            return unasked("the recorder is gone");
        }
        if let Ok(mut stopped) = answer.recv_timeout(limit) {
            // As the caller saw it, the wait for the recorder's thread included.
            stopped.inside = since.elapsed();
            return stopped;
        }
        // Stop always answers (3.6). The recorder and this agree under one lock on who had
        // the last word, so a file that closed in this very instant is not also given up.
        let Ok(mut verdict) = self.common.verdict.lock() else {
            return unasked("the recorder is gone");
        };
        if let Ok(stopped) = answer.try_recv() {
            return stopped;
        }
        *verdict = Verdict::GivenUp;
        if let Some(over) = self.common.over.lock().ok().and_then(|over| over.clone()) {
            over.store(true, Ordering::SeqCst);
        }
        let pictures = self.common.pictures.load(Ordering::SeqCst);
        let said = format!(
            "the file did not close within {:.0} seconds",
            limit.as_secs_f64()
        );
        let working = self
            .common
            .working
            .lock()
            .ok()
            .and_then(|working| working.clone())
            .unwrap_or_default();
        let _ = self.ends_in.send(Ended {
            why,
            outcome: Outcome::Left {
                working,
                why: said.clone(),
            },
            pictures,
            seconds: f64::from(pictures) / f64::from(super::FPS),
            closing: since.elapsed().as_secs_f64(),
            keeping: 0.0,
            report: Report::default(),
        });
        Stopped {
            closed: Err(said),
            inside: since.elapsed(),
            pictures,
        }
    }

    /// What happened to the computer, said by whoever watches for it (`watch.rs`), or put in
    /// by a check.
    pub fn down(&self, why: Why) {
        let _ = self.asks.send(Ask::Down(why));
    }

    /// The next recording that is over, waited for so long. Every recording that began
    /// ends here exactly once.
    pub fn next_end(&self, wait: Duration) -> Option<Ended> {
        self.ends.lock().ok()?.recv_timeout(wait).ok()
    }
}

/// How much room the disk under a folder has left for this user.
pub fn free_space(folder: &Path) -> Option<u64> {
    let name = HSTRING::from(folder);
    let mut free = 0u64;
    unsafe { GetDiskFreeSpaceExW(PCWSTR(name.as_ptr()), Some(&mut free), None, None) }.ok()?;
    Some(free)
}

/// What the disk's thread did beside a recording.
#[derive(Default)]
struct Flushed {
    times: u32,
    slowest: f64,
    said: Option<String>,
}

/// Beside a recording: has Windows put the working file on the disk every two seconds,
/// through a handle of its own, so that a power cut costs seconds (3.6); and watches the
/// room left, so that the recording ends while there is still room to keep it.
fn disk(
    working: PathBuf,
    over: Arc<AtomicBool>,
    floor_above_free: Option<u64>,
    asks: Sender<Ask>,
) -> Flushed {
    let mut flushed = Flushed::default();
    let folder = working.parent().map(Path::to_path_buf).unwrap_or_default();
    let reserve = match floor_above_free {
        Some(above) => free_space(&folder).unwrap_or(0).saturating_add(above),
        None => RESERVE,
    };
    let other = match std::fs::OpenOptions::new().write(true).open(&working) {
        Ok(other) => Some(other),
        Err(err) => {
            flushed.said = Some(format!("not opened a second time: {err}"));
            None
        }
    };
    let (mut flush_at, mut look_at) = (
        Instant::now() + FLUSH_EVERY,
        Instant::now() + Duration::from_secs(1),
    );
    let mut told = false;
    while !over.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(20));
        let now = Instant::now();
        if now >= look_at {
            look_at += Duration::from_secs(1);
            // Keeping a recording takes a second copy of it (3.6).
            let length = std::fs::metadata(&working).map_or(0, |it| it.len());
            if !told && free_space(&folder).is_some_and(|free| free < length + reserve) {
                told = true;
                let _ = asks.send(Ask::Down(Why::DiskFull));
            }
        }
        if now >= flush_at {
            flush_at += FLUSH_EVERY;
            if let Some(other) = &other {
                let since = Instant::now();
                match other.sync_all() {
                    Ok(()) => {
                        flushed.times += 1;
                        flushed.slowest =
                            flushed.slowest.max(since.elapsed().as_secs_f64() * 1000.0);
                    }
                    Err(err) => {
                        flushed
                            .said
                            .get_or_insert(format!("not put on the disk: {err}"));
                    }
                }
            }
        }
    }
    flushed
}

/// One recording, on the recorder's thread.
struct Recording {
    folder: PathBuf,
    working: PathBuf,
    shape: Shape,
    encoder: Encoder,
    faults: Faults,
    // Let go in this order at the end: the writer first, by `end`, and the capture only
    // after the file is closed (3.2).
    writer: Option<Writer<'static>>,
    last: Option<IMFSample>,
    held: Option<Nv12>,
    frames: Frames<'static>,
    converter: Converter<'static>,
    _card: Card<'static>,
    over: Arc<AtomicBool>,
    disk: Option<std::thread::JoinHandle<Flushed>>,
    /// The release, on Windows' clock, moved on by every pause so that the paused time is
    /// in neither the pictures nor the sound.
    epoch: i64,
    paused_at: Option<i64>,
    begun: bool,
    /// The next picture's number.
    n: u32,
    seen: usize,
    blocked: bool,
    looked: Instant,
    /// The sources listened to, from when the recording was made ready.
    ears: Option<Ears>,
    mixer: Mixer,
    /// The recording's clock as the sound reads it: the release and every pause.
    clock: Clock,
    pcm: Vec<i16>,
    report: Report,
}

impl Recording {
    fn prepare(media: &'static Media, wanted: &Wanted) -> Result<(Recording, Ready), Refused> {
        let since = Instant::now();
        let area = Area::of(wanted.rect).map_err(Refused::Other)?;
        let (width, height) = (area.inside.width, area.inside.height);
        if width.min(height) < 64 {
            return Err(Refused::Other(
                "an area under 64 by 64 is not recorded".to_string(),
            ));
        }
        let shape = Shape::of(width, height);
        std::fs::create_dir_all(&wanted.folder)
            .map_err(|err| Refused::Other(format!("the recording's folder: {err}")))?;
        if free_space(&wanted.folder).is_some_and(|free| free < RESERVE) {
            return Err(Refused::Disk);
        }
        let working = wanted.folder.join(WORKING);
        // A working file found here is an earlier recording's, and recovery's to deal with.
        if working.exists() {
            return Err(Refused::Other(
                "a recording was left unfinished in this folder".to_string(),
            ));
        }
        // And a kept one is never written over: a recording has a folder of its own.
        if wanted.folder.join(KEPT).exists() {
            return Err(Refused::Other(
                "this folder already holds a recording".to_string(),
            ));
        }
        let (card, name) = Card::open_for(media, area.display).map_err(Refused::Other)?;
        // The capture first: its first frame comes while the encoder is being found.
        let frames = Frames::start(
            &card,
            &area,
            Options {
                pointer: wanted.pointer,
                border: Border::AskedOff,
            },
        )
        .map_err(refusal)?;
        frames.quiet();
        if wanted.faults.withhold.is_some() {
            frames.withhold(true);
        }
        let converter = Converter::new(&card, (width, height), shape).map_err(Refused::Other)?;
        let encoder = Encoder::of(shape);
        let writer = Writer::create(
            &card,
            &working,
            shape,
            Container::Direct { fragment: None },
            STEPS,
            encoder,
        )
        .map_err(|why| {
            // What it had opened of the file is not left for a later start to puzzle over.
            let _ = std::fs::remove_file(&working);
            Refused::Other(why)
        })?;
        let ready = Ready {
            shape,
            card: name,
            transforms: writer.transforms(),
            border: frames.border.clone(),
            took: since.elapsed(),
        };
        let over = frames.over();
        // Listened to from here, so that a microphone Windows refuses is known before the
        // release; nothing heard before the release is kept (3.5).
        let sounds = wanted.sounds;
        // Always, even with both switched off: a switch can be thrown while it runs (S5.11),
        // and a source that is off opens nothing.
        let ears = Some(Ears::open(sounds));
        let mut mixer = Mixer::new(!wanted.faults.not_correcting);
        if let Some((source, every)) = wanted.faults.fast_card {
            mixer.runs_fast(place(source), every);
        }
        Ok((
            Recording {
                folder: wanted.folder.clone(),
                working,
                shape,
                encoder,
                faults: wanted.faults.clone(),
                writer: Some(writer),
                last: None,
                held: None,
                frames,
                converter,
                _card: card,
                over,
                disk: None,
                epoch: 0,
                paused_at: None,
                begun: false,
                n: 0,
                seen: 0,
                blocked: false,
                looked: Instant::now(),
                ears,
                mixer,
                clock: Clock::new(0),
                pcm: Vec::new(),
                report: Report::default(),
            },
            ready,
        ))
    }

    fn running(&self) -> bool {
        self.begun && self.paused_at.is_none()
    }

    /// The release. From here the display is kept on, no screen saver starts, and the file
    /// is put on the disk.
    fn begin(&mut self, asks: &Sender<Ask>) {
        self.epoch = now();
        self.begun = true;
        self.clock = Clock::new(self.epoch);
        if let Some(ears) = &self.ears {
            ears.hear_from(self.epoch);
        }
        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
        }
        self.report.saver = saver::hold(&self.folder);
        let (working, over, floor, asks) = (
            self.working.clone(),
            self.over.clone(),
            self.faults.floor_above_free,
            asks.clone(),
        );
        self.disk = std::thread::Builder::new()
            .name("recon-recorder-disk".to_string())
            .spawn(move || disk(working, over, floor, asks))
            .ok();
    }

    /// When picture `n` is owed, on Windows' clock.
    fn due(&self, n: u32) -> i64 {
        self.epoch + self.shape.time(n)
    }

    /// Hands over every picture that is owed by now, and says how long to wait for the next.
    fn tick(&mut self, common: &Common) -> Result<Duration, Why> {
        let now = now();
        let at = (now - self.epoch) as f64 / SECOND as f64;
        if let Some(seconds) = self.faults.withhold {
            if at >= seconds {
                self.frames.withhold(false);
                self.faults.withhold = None;
            }
        }
        if self
            .frames
            .closed(self.faults.capture_closes.is_some_and(|when| at >= when))
        {
            return Err(Why::CaptureClosed);
        }
        if self.frames.misfit() {
            return Err(Why::DisplayChanged);
        }
        let due = self.due(self.n);
        if now < due {
            let left = Duration::from_nanos((due - now) as u64 * 100);
            return Ok(left.min(Duration::from_millis(10)));
        }
        if self.n > 0 && now - due > STOOD_STILL {
            return Err(Why::StoodStill((now - due) as f64 / SECOND as f64));
        }
        if self.frames.newest().1 == 0 {
            // The first frame has not come. The picture is filled back to the release when
            // it does, and a display that delivers none ends the recording (3.4).
            if now - self.epoch > NO_FRAMES {
                return Err(Why::NoFrames);
            }
            return Ok(Duration::from_millis(2));
        }
        self.report.latest = self
            .report
            .latest
            .max((now - due) as f64 * 1000.0 / SECOND as f64);
        if self.n == 0 && self.faults.sound_waits_for_the_picture {
            if let Some(ears) = &self.ears {
                ears.hear_from(now);
                ears.take();
            }
        }
        while self.due(self.n) <= now {
            self.hand(at)?;
            common.pictures.store(self.n, Ordering::SeqCst);
        }
        self.sound(now, false)?;
        if let Some(ears) = &self.ears {
            for source in [Source::Microphone, Source::Computer] {
                common.hearing[place(source)].store(ears.state(source) as u8, Ordering::SeqCst);
                common.levels[place(source)].store(ears.level(source).to_bits(), Ordering::SeqCst);
            }
        }
        if self.looked.elapsed() >= Duration::from_secs(1) {
            self.looked = Instant::now();
            if let Some((pictures, bytes)) = self.writer.as_ref().and_then(Writer::behind) {
                self.report.behind = (
                    self.report.behind.0.max(pictures),
                    self.report.behind.1.max(bytes),
                );
            }
        }
        Ok(Duration::ZERO)
    }

    /// One picture to the encoder: the screen's newest, or the one before again when no
    /// frame has come since.
    fn hand(&mut self, at: f64) -> Result<(), Why> {
        let on_purpose = || "put in on purpose".to_string();
        if self.faults.card_lost.is_some_and(|when| at >= when) {
            return Err(Why::Card(on_purpose()));
        }
        let n = self.n;
        let since = Instant::now();
        let writer = self
            .writer
            .as_ref()
            .ok_or(Why::Encoder("the file was already closed".to_string()))?;
        let (picture, come) = self.frames.newest();
        let new = come != self.seen;
        if self.faults.encoder_dies.is_some_and(|when| at >= when) {
            return Err(Why::Encoder(on_purpose()));
        }
        if let Some((when, seconds)) = self.faults.writer_blocks {
            if at >= when && !self.blocked {
                self.blocked = true;
                std::thread::sleep(Duration::from_secs_f64(seconds));
            }
        }
        match self.encoder {
            Encoder::Card => {
                let sample = match &self.last {
                    Some(first) if !new => {
                        self.report.again += 1;
                        self.converter.again(first, n).map_err(Why::Card)?
                    }
                    _ => {
                        let converted = self.converter.convert(picture, n).map_err(Why::Card)?;
                        self.last = Some(converted.clone());
                        self.report.converted += 1;
                        converted
                    }
                };
                writer.picture(&sample).map_err(Why::Encoder)?;
            }
            // Windows' own encoder takes its pictures from memory.
            Encoder::Software => {
                if new || self.held.is_none() {
                    let converted = self.converter.convert(picture, n).map_err(Why::Card)?;
                    self.held = Some(self.converter.peek(&converted).map_err(Why::Card)?);
                    self.report.converted += 1;
                } else {
                    self.report.again += 1;
                }
                let held = self.held.as_ref().ok_or(Why::Card(on_purpose()))?;
                writer.picture_from_memory(held, n).map_err(Why::Encoder)?;
            }
        }
        self.seen = come;
        self.n += 1;
        self.report.longest = self
            .report
            .longest
            .max(since.elapsed().as_secs_f64() * 1000.0);
        Ok(())
    }

    /// Lays every packet that has come, and hands the writer the two sources' sum as far
    /// as a tenth of a second behind the clock: a packet that describes a moment arrives
    /// after it. With `last`, as far as the pictures go, since nothing more is coming.
    /// Never past the pictures: both tracks end together (3.5).
    fn sound(&mut self, now: i64, last: bool) -> Result<(), Why> {
        if let Some(ears) = &self.ears {
            for heard in ears.take() {
                if let Some((skip, keep, at)) = self.clock.part(heard.stamp, heard.frames.len()) {
                    self.mixer.place(
                        place(heard.source),
                        at,
                        &heard.frames[skip..skip + keep],
                        Said {
                            after_a_gap: heard.after_a_gap,
                        },
                    );
                }
            }
        }
        let pictures = self.shape.time(self.n) * mix::RATE / SECOND;
        let until = if last {
            pictures
        } else {
            pictures.min(self.clock.sample(now - mix::BEHIND))
        };
        self.pcm.clear();
        let first = self.mixer.take(until, last, &mut self.pcm);
        match &self.writer {
            Some(writer) if !self.pcm.is_empty() => writer
                .sound(first.max(0) as u64, &self.pcm)
                .map_err(Why::Encoder),
            _ => Ok(()),
        }
    }

    fn pause(&mut self) {
        let at = now();
        self.paused_at = Some(at);
        self.clock.pause(at);
        if let Some(ears) = &self.ears {
            ears.deaf_from(at);
        }
    }

    /// The paused time is taken out of the clock, for the pictures and for the sound (3.4).
    fn resume(&mut self) -> bool {
        let Some(paused) = self.paused_at.take() else {
            return false;
        };
        let at = now();
        self.epoch += at - paused;
        self.clock.resume(at);
        if let Some(ears) = &self.ears {
            ears.hear_from(at);
        }
        true
    }

    /// The sound's own end: what the sources still had on its way is waited for a moment,
    /// and the sum is handed on as far as the pictures go.
    fn settle(&mut self) {
        if self.begun {
            if self.ears.is_some() && self.paused_at.is_none() {
                // A microphone's packet reaches Recon up to 21 ms after its first sample.
                std::thread::sleep(Duration::from_millis(40));
            }
            let _ = self.sound(now(), true);
        }
    }

    /// The listening stops, and what became of each source is written down. After the file
    /// is closed and whoever asked is answered: a thread that is slow to let go costs
    /// neither.
    fn hear_out(&mut self) {
        if let Some(ears) = self.ears.take() {
            let states: Vec<(Source, Hearing)> = [Source::Microphone, Source::Computer]
                .into_iter()
                .map(|source| (source, ears.state(source)))
                .collect();
            for (source, listened) in ears.close() {
                self.report.sound.push(Sounded {
                    source,
                    state: states
                        .iter()
                        .find(|(one, _)| *one == source)
                        .map_or(Hearing::Off, |(_, state)| *state),
                    laid: self.mixer.laid(place(source)).clone(),
                    listened,
                });
            }
        }
    }

    /// What a recording made ready and never begun leaves: nothing.
    fn cancel(mut self) {
        self.over.store(true, Ordering::SeqCst);
        if let Some(writer) = self.writer.take() {
            writer.abandon();
        }
        let _ = std::fs::remove_file(&self.working);
    }
}

/// The one way down (3.6): stop feeding, close the file, and only then let the capture go.
/// Whoever asked is answered as soon as the file is closed; keeping it follows on a thread
/// of its own, so the recorder is free at once.
fn end(
    mut recording: Recording,
    why: Why,
    reply: Option<Sender<Stopped>>,
    common: &Common,
    ends: &Sender<Ended>,
) {
    let since = Instant::now();
    common.set(State::Ending);
    for n in [0, 1] {
        common.hearing[n].store(Hearing::Off as u8, Ordering::SeqCst);
        common.levels[n].store(0, Ordering::SeqCst);
    }
    recording.over.store(true, Ordering::SeqCst);
    recording.report.awake = unsafe { SetThreadExecutionState(ES_CONTINUOUS) }.0;
    recording.report.back = recording.frames.back();
    saver::back(&recording.folder);
    if let Some(flushed) = recording.disk.take().and_then(|disk| disk.join().ok()) {
        recording.report.flushes = flushed.times;
        recording.report.slowest_flush = flushed.slowest;
        recording.report.flushing = flushed.said;
    }
    let pictures = recording.n;
    let seconds = recording.shape.time(pictures) as f64 / SECOND as f64;
    // The notice of a lock comes after the lock: the end is cut back, and the cut written
    // down before the file is closed, so that a recovery at a later start cuts there too.
    let cut = (why == Why::Locked && !recording.faults.no_cut).then(|| {
        let off = (f64::from(recording.shape.rate) * CUT_BACK).round() as u32;
        recording.shape.time(pictures.saturating_sub(off))
    });
    if let Some(cut) = cut {
        let _ = std::fs::write(recording.folder.join(CUT), cut.to_string());
    }
    recording.settle();
    let closed = match recording.writer.take() {
        Some(writer) => writer.close(recording.faults.closing.unwrap_or(Closing::Whole)),
        None => Ok(()),
    };
    let closing = since.elapsed().as_secs_f64();
    let (folder, working) = (recording.folder.clone(), recording.working.clone());

    // Who had the last word: a caller that stopped waiting has already said the file is left.
    let given_up = {
        let mut verdict = match common.verdict.lock() {
            Ok(verdict) => verdict,
            Err(poisoned) => poisoned.into_inner(),
        };
        let given_up = *verdict == Verdict::GivenUp;
        *verdict = Verdict::Open;
        if !given_up {
            if let Some(reply) = reply {
                let _ = reply.send(Stopped {
                    closed: closed.clone(),
                    inside: since.elapsed(),
                    pictures,
                });
            }
        }
        given_up
    };
    recording.hear_out();
    if !given_up {
        let over = Ended {
            why,
            outcome: Outcome::Nothing,
            pictures,
            seconds,
            closing,
            keeping: 0.0,
            report: recording.report.clone(),
        };
        let left = |why: String| Outcome::Left {
            working: working.clone(),
            why,
        };
        let outcome = match (&closed, pictures) {
            // Not one picture: there is nothing to keep or to recover, whatever the writer
            // made of being closed with nothing in it.
            (_, 0) => {
                let _ = std::fs::remove_file(&working);
                let _ = std::fs::remove_file(folder.join(CUT));
                Some(Outcome::Nothing)
            }
            // Windows gives a program a few seconds: the copying waits for the next start.
            _ if over.why == Why::ShuttingDown => {
                Some(left("Windows was shutting down".to_string()))
            }
            (Err(why), _) => Some(left(why.clone())),
            (Ok(()), _) => {
                // The copying is the long part of a long recording, and the recorder does
                // not wait for it.
                let (ends, over) = (ends.clone(), over.clone());
                std::thread::Builder::new()
                    .name("recon-recorder-keep".to_string())
                    .spawn(move || {
                        let since = Instant::now();
                        let outcome =
                            keep(&folder, cut, false).unwrap_or_else(|why| Outcome::Left {
                                working: folder.join(WORKING),
                                why,
                            });
                        let _ = ends.send(Ended {
                            outcome,
                            keeping: since.elapsed().as_secs_f64(),
                            ..over
                        });
                    })
                    // With no thread to copy on, the file stays as it is, closed and whole,
                    // and the next start keeps it.
                    .err()
                    .map(|err| left(format!("no thread to keep it on: {err}")))
            }
        };
        if let Some(outcome) = outcome {
            let _ = ends.send(Ended { outcome, ..over });
        }
    }
    // Only now the capture and what it drew with: a hang or a crash in letting them go can
    // no longer cost the recording, its answer or its keeping (3.2).
    drop(recording);
    if let Ok(mut over) = common.over.lock() {
        *over = None;
    }
    common.set(State::Idle);
}

/// The working file made into the kept one (3.6): written beside it under a name of its
/// own, given its lasting name only once it is whole on the disk, and the working file let
/// go only after that. `proved` is for a file this run did not close itself.
fn keep(folder: &Path, cut: Option<i64>, proved: bool) -> Result<Outcome, String> {
    let (working, unfinished, kept) = (
        folder.join(WORKING),
        folder.join(UNFINISHED),
        folder.join(KEPT),
    );
    let found = Working::open(&working)?;
    let found = if proved {
        found.proved(&working)?
    } else {
        found
    };
    let found = match cut {
        Some(at) => found.cut(at),
        None => found,
    };
    if found.pictures() == 0 {
        let _ = std::fs::remove_file(&working);
        let _ = std::fs::remove_file(folder.join(CUT));
        return Ok(Outcome::Nothing);
    }
    let Kept {
        pictures, bytes, ..
    } = found.keep(&working, &unfinished)?;
    std::fs::rename(&unfinished, &kept).map_err(|err| format!("the kept file named: {err}"))?;
    let _ = std::fs::remove_file(&working);
    let _ = std::fs::remove_file(folder.join(CUT));
    Ok(Outcome::Kept {
        file: kept,
        pictures,
        bytes,
    })
}

/// What a start found in a recording's folder.
#[derive(Clone, Debug, PartialEq)]
pub enum Recovered {
    /// No working file: nothing was left unfinished.
    Nothing,
    /// The working file is another program's still, or this one's: it is not orphaned.
    InUse,
    /// The recording had been kept already, and only the working file was left to let go.
    AlreadyKept,
    /// Nothing whole was in it, and it is gone.
    Removed,
    /// Proved, kept, and the working file let go. `stopped` is where the working file stopped
    /// making sense, when it did before its end.
    Kept {
        file: PathBuf,
        pictures: usize,
        bytes: u64,
        closed: bool,
        stopped: Option<String>,
    },
}

/// The next start (3.6): a working file left in a recording's folder is proved sample by
/// sample, whether the writer closed it or not, and kept as far as it stands.
pub fn recover(folder: &Path) -> Result<Recovered, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let (working, unfinished, kept) = (
        folder.join(WORKING),
        folder.join(UNFINISHED),
        folder.join(KEPT),
    );
    if !working.exists() {
        // A kept file half written is never under the lasting name, so this is only litter.
        let _ = std::fs::remove_file(&unfinished);
        saver::back(folder);
        return Ok(Recovered::Nothing);
    }
    // Orphaned is: nobody else has it open.
    if std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(&working)
        .is_err()
    {
        return Ok(Recovered::InUse);
    }
    // The recording that held the screen saver off is gone: it is let back (C30).
    saver::back(folder);
    let _ = std::fs::remove_file(&unfinished);
    // The lasting name is given only to a whole file, and the working file let go after.
    if kept.exists() {
        let _ = std::fs::remove_file(&working);
        let _ = std::fs::remove_file(folder.join(CUT));
        return Ok(Recovered::AlreadyKept);
    }
    let cut = std::fs::read_to_string(folder.join(CUT))
        .ok()
        .and_then(|text| text.trim().parse().ok());
    // A file that cannot be read is left where it is: only what it holds decides.
    super::boxes::Walk::of(&working)?;
    let Ok(found) = Working::open(&working) else {
        // It does not even say what its pictures are.
        let _ = std::fs::remove_file(&working);
        let _ = std::fs::remove_file(folder.join(CUT));
        return Ok(Recovered::Removed);
    };
    let (closed, stopped) = (found.closed, found.stopped.clone());
    drop(found);
    match keep(folder, cut, true)? {
        Outcome::Kept {
            file,
            pictures,
            bytes,
        } => Ok(Recovered::Kept {
            file,
            pictures,
            bytes,
            closed,
            stopped,
        }),
        _ => Ok(Recovered::Removed),
    }
}

/// The recorder's thread. It never ends and never leaves COM: closing a capture and then
/// leaving the thread's apartment is a known crash (3.2).
fn recorder(asked: Receiver<Ask>, asks: Sender<Ask>, common: Arc<Common>, ends: Sender<Ended>) {
    let media: Result<&'static Media, String> = Media::start()
        .map(|media| &*Box::leak(Box::new(media)))
        .map_err(|why| why.to_string());
    let mut held: Option<Recording> = None;
    let no_recording = || Err("no recording is being made".to_string());
    loop {
        // An end the caller stopped waiting for: the file is let go, for the next start.
        if common.given_up() {
            if let Some(mut recording) = held.take() {
                recording.over.store(true, Ordering::SeqCst);
                unsafe {
                    SetThreadExecutionState(ES_CONTINUOUS);
                }
                saver::back(&recording.folder);
                if let Some(disk) = recording.disk.take() {
                    let _ = disk.join();
                }
                if let Some(writer) = recording.writer.take() {
                    let _ = writer.close(recording.faults.closing.unwrap_or(Closing::Whole));
                }
                drop(recording);
            }
            if let Ok(mut verdict) = common.verdict.lock() {
                *verdict = Verdict::Open;
            }
            if let Ok(mut over) = common.over.lock() {
                *over = None;
            }
            common.set(State::Idle);
        }
        let ask = if held.as_ref().is_some_and(Recording::running) {
            match asked.try_recv() {
                Ok(ask) => Some(ask),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => return,
            }
        } else {
            match asked.recv() {
                Ok(ask) => Some(ask),
                Err(_) => return,
            }
        };
        let Some(ask) = ask else {
            let ticked = held.as_mut().map(|recording| recording.tick(&common));
            match ticked {
                Some(Ok(wait)) if !wait.is_zero() => std::thread::sleep(wait),
                Some(Err(why)) => {
                    if let Some(recording) = held.take() {
                        end(recording, why, None, &common, &ends);
                    }
                }
                _ => {}
            }
            continue;
        };
        match ask {
            Ask::Prepare(wanted, reply) => {
                let made = match (&held, &media) {
                    (Some(_), _) => Err(Refused::Busy("A recording is already being made.")),
                    (None, Err(words)) => Err(Refused::Unavailable(words.clone())),
                    (None, Ok(media)) => Recording::prepare(media, &wanted),
                };
                let _ = reply.send(made.map(|(recording, ready)| {
                    if let Ok(mut over) = common.over.lock() {
                        *over = Some(recording.over.clone());
                    }
                    if let Ok(mut working) = common.working.lock() {
                        *working = Some(recording.working.clone());
                    }
                    common.pictures.store(0, Ordering::SeqCst);
                    held = Some(recording);
                    common.set(State::Ready);
                    ready
                }));
            }
            Ask::Begin(reply) => {
                let _ = reply.send(match &mut held {
                    Some(recording) if !recording.begun => {
                        recording.begin(&asks);
                        common.set(State::Recording);
                        Ok(())
                    }
                    Some(_) => Err("the recording has begun already".to_string()),
                    None => no_recording(),
                });
            }
            Ask::Cancel(reply) => {
                let _ = reply.send(match held.take() {
                    Some(recording) if !recording.begun => {
                        recording.cancel();
                        if let Ok(mut over) = common.over.lock() {
                            *over = None;
                        }
                        common.set(State::Idle);
                        Ok(())
                    }
                    Some(recording) => {
                        held = Some(recording);
                        Err("a recording that has begun is stopped, not cancelled".to_string())
                    }
                    None => no_recording(),
                });
            }
            Ask::Pause(reply) => {
                let _ = reply.send(match &mut held {
                    Some(recording) if recording.running() => {
                        recording.pause();
                        common.set(State::Paused);
                        Ok(())
                    }
                    Some(_) => Err("the recording is not running".to_string()),
                    None => no_recording(),
                });
            }
            Ask::Sounds(sounds, reply) => {
                let _ = reply.send(match &held {
                    Some(recording) => {
                        if let Some(ears) = &recording.ears {
                            ears.want(sounds);
                        }
                        Ok(())
                    }
                    None => no_recording(),
                });
            }
            Ask::Resume(reply) => {
                let _ = reply.send(match &mut held {
                    Some(recording) => {
                        if recording.resume() {
                            common.set(State::Recording);
                            Ok(())
                        } else {
                            Err("the recording is not paused".to_string())
                        }
                    }
                    None => no_recording(),
                });
            }
            Ask::Stop(why, reply) => match held.take() {
                Some(recording) if recording.begun => {
                    end(recording, why, Some(reply), &common, &ends);
                }
                // Made ready and never begun: nothing to stop, and nothing kept.
                Some(recording) => {
                    recording.cancel();
                    if let Ok(mut over) = common.over.lock() {
                        *over = None;
                    }
                    common.set(State::Idle);
                    let _ = reply.send(Stopped {
                        closed: Err("no recording had begun".to_string()),
                        inside: Duration::ZERO,
                        pictures: 0,
                    });
                }
                None => {
                    let _ = reply.send(Stopped {
                        closed: Err("no recording is being made".to_string()),
                        inside: Duration::ZERO,
                        pictures: 0,
                    });
                }
            },
            Ask::Down(why) => {
                if held.as_ref().is_some_and(|recording| recording.begun) {
                    if let Some(recording) = held.take() {
                        end(recording, why, None, &common, &ends);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_access_denied_is_said_as_the_privacy_setting_and_anything_else_as_itself() {
        let refused = refusal("the capture session: Access is denied. (0x80070005)".to_string());
        assert_eq!(refused, Refused::Privacy);
        let words = refused.to_string();
        assert!(words.contains("Screenshots and video recording"), "{words}");
        assert!(words.contains("company"), "{words}");
        let other = refusal("the pool of frames: no such interface (0x80004002)".to_string());
        assert!(matches!(other, Refused::Other(_)));
    }

    #[test]
    fn every_end_has_words_of_its_own_and_none_carries_windows_own_error() {
        let ends = [
            Why::Stopped,
            Why::Quit,
            Why::ShuttingDown,
            Why::Locked,
            Why::DisplayChanged,
            Why::Slept,
            Why::DisplayOff,
            Why::CaptureClosed,
            Why::NoFrames,
            Why::StoodStill(7.0),
            Why::Card("the picture converted: 0x887A0005".to_string()),
            Why::Encoder("a picture written: 0xC00D36B2".to_string()),
            Why::DiskFull,
        ];
        let words: Vec<String> = ends.iter().map(Why::to_string).collect();
        for (n, one) in words.iter().enumerate() {
            assert!(!one.contains("0x"), "{one}");
            assert!(one.ends_with('.'), "{one}");
            assert!(!words[..n].contains(one), "said twice: {one}");
        }
    }

    #[test]
    fn a_folder_with_no_working_file_has_nothing_to_recover_and_loses_only_a_half_kept_file() {
        let folder = std::env::current_exe()
            .expect("the test executable")
            .with_file_name(format!("engine-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        std::fs::write(folder.join(UNFINISHED), b"half").expect("a file");
        std::fs::write(folder.join(KEPT), b"whole").expect("a file");
        assert_eq!(recover(&folder), Ok(Recovered::Nothing));
        assert!(!folder.join(UNFINISHED).exists());
        assert!(folder.join(KEPT).exists());

        // The crash fell between the lasting name and letting the working file go.
        std::fs::write(folder.join(WORKING), b"left").expect("a file");
        assert_eq!(recover(&folder), Ok(Recovered::AlreadyKept));
        assert!(!folder.join(WORKING).exists());
        assert_eq!(std::fs::read(folder.join(KEPT)).expect("kept"), b"whole");

        // One with nothing whole in it is removed quietly.
        std::fs::remove_file(folder.join(KEPT)).expect("removed");
        std::fs::write(folder.join(WORKING), vec![0u8; 4096]).expect("a file");
        assert_eq!(recover(&folder), Ok(Recovered::Removed));
        assert!(!folder.join(WORKING).exists());

        // One that somebody still has open is not orphaned, and is left alone.
        std::fs::write(folder.join(WORKING), b"being written").expect("a file");
        let holding = std::fs::File::open(folder.join(WORKING)).expect("opened");
        assert_eq!(recover(&folder), Ok(Recovered::InUse));
        drop(holding);
        assert!(folder.join(WORKING).exists());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
