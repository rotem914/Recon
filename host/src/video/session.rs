//! A recording a person makes (the plan's 3.10 and 3.13; step S5.11): from the release in
//! capture mode, with Ctrl counting, to Stop.
//!
//! The area goes to the recorder through the store's own door (`recorded.rs`), the outline
//! and the bar come up (`bar.rs`), and one thread waits for the recording's end, however it
//! ends: Stop on the bar or in the tray, X, or something that happened to the computer.
//! Then the bar goes, Recon comes forward on the recording (C10), and a recording that
//! ended by itself says why.
//!
//! The two sound switches are the bar's (C9, Rotem's answer of 2026-12-30). They are
//! remembered in the settings file and thrown while a recording runs: a source switched off
//! is not listened to at all, and lies in the file as silence from that moment.
//!
//! Throwing a recording away is for good, and asked once first (C7). While the question
//! stands the recording is paused, so nothing of the asking is in a recording he keeps.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};

use super::engine::{engine, Faults, Outcome, State, Why};
use super::listen::{Hearing, Sounds};
use super::recorded;
use super::sound::Source;
use crate::capture::coords::DesktopRect;

/// How long a word stands on the bar where the time is.
const WORD: Duration = Duration::from_secs(4);
/// A microphone that is on and has given nothing at all for this long is said so, once:
/// one that is muted on its own switch gives exact silence, which no room does.
const QUIET: Duration = Duration::from_secs(3);
/// Under this, of 1, a microphone has given nothing: 70 decibels under full.
const NOTHING: f32 = 0.0003;

pub const TRAY_PAUSE: &str = "Pause recording";
const TRAY_RESUME: &str = "Resume recording";

/// Windows' own setting, when it keeps its border around the screen through a recording
/// (the plan's 3.2): no code removes it, so the person is told where the setting is, once
/// in a run of Recon. The border is on the screen only, never in the recording.
const BORDER: &str = "Windows drew its border around the screen while this was recorded. It \
is not in the recording. To switch it off: Windows Settings, Privacy & security, Screenshot \
borders, Let desktop apps turn off the screenshot border.";
static BORDER_SAID: AtomicBool = AtomicBool::new(false);

struct Session {
    id: u64,
    rect: DesktopRect,
    sounds: Sounds,
    /// The question whether to throw it away stands; and whether it was running when asked.
    asking: Option<bool>,
    /// X was answered with yes: nothing of it is kept.
    thrown: bool,
    /// A word for a moment, and since when.
    word: Option<(String, Instant)>,
    /// What each source was doing the last time it was looked at, so a change is said once.
    last: [Hearing; 2],
    /// Since when the microphone has been on and given nothing, and whether that was said.
    quiet: Option<Instant>,
    quiet_said: bool,
    /// Windows refused to leave its border off.
    bordered: bool,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// The checks' stand-in for a microphone pulled out: while set, the microphone is shown as
/// switched on and gone, whatever the recorder says of it. No device is touched.
static GONE: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "stage0-checks")]
pub fn plant_microphone_gone(gone: bool) {
    GONE.store(gone, Ordering::SeqCst);
}

/// What the bar shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub rect: DesktopRect,
    /// The recording's length so far, in seconds: it stands still through a pause.
    pub seconds: u32,
    pub paused: bool,
    /// Stop was pressed, or the recording ended by itself: the file is being closed.
    pub ending: bool,
    /// The question whether to throw the recording away stands on the bar.
    pub asking: bool,
    /// A word that stands where the time is, for a moment.
    pub word: Option<String>,
    /// Each sound: whether its switch is on, whether it can be had, how loud it is of 1.
    pub microphone: Sound,
    pub computer: Sound,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub on: bool,
    /// Switched on and not to be had: no device, taken by another program, or shut by
    /// Windows' privacy settings.
    pub missing: bool,
    pub level: f32,
}

/// The tray's menu and the two items a recording adds to it (3.10): they join the menu at
/// the release and leave it at the end.
pub struct Tray {
    pub menu: Menu<tauri::Wry>,
    pub pause: MenuItem<tauri::Wry>,
    pub stop: MenuItem<tauri::Wry>,
    pub line: PredefinedMenuItem<tauri::Wry>,
}

static TRAY: Mutex<Option<Tray>> = Mutex::new(None);

pub fn set_tray(tray: Tray) {
    if let Ok(mut slot) = TRAY.lock() {
        *slot = Some(tray);
    }
}

/// The tray's menu gains Pause and Stop, or loses them. On a thread of its own: the menu
/// is changed on the window's thread, which is waited for, and whoever asks has a
/// recording to see to.
fn tray_recording(recording: bool) {
    std::thread::spawn(move || {
        let Ok(tray) = TRAY.lock() else {
            return;
        };
        let Some(tray) = tray.as_ref() else {
            return;
        };
        let result = if recording {
            let _ = tray.pause.set_text(TRAY_PAUSE);
            tray.menu
                .prepend_items(&[&tray.pause, &tray.stop, &tray.line])
        } else {
            tray.menu
                .remove(&tray.pause)
                .and(tray.menu.remove(&tray.stop))
                .and(tray.menu.remove(&tray.line))
        };
        if let Err(err) = result {
            crate::log(&format!("recording: the tray's menu NOT changed: {err}"));
        }
    });
}

/// The tray's Pause item says what a press of it does now. Called by the bar, off the
/// window's thread, when a pause begins or ends.
pub fn tray_paused(paused: bool) {
    std::thread::spawn(move || {
        if let Ok(tray) = TRAY.lock() {
            if let Some(tray) = tray.as_ref() {
                let _ = tray
                    .pause
                    .set_text(if paused { TRAY_RESUME } else { TRAY_PAUSE });
            }
        }
    });
}

/// Whether a recording is being made by a person now.
pub fn running() -> bool {
    SESSION.lock().is_ok_and(|session| session.is_some())
}

/// The release with Ctrl counting: the area is recorded from this moment. Refused with the
/// words a person reads, and then nothing was begun.
pub fn start(rect: DesktopRect) -> Result<(), String> {
    if running() || engine().state() != State::Idle {
        return Err("A recording is already being made.".to_string());
    }
    let (microphone, computer) = crate::config::recording_sounds();
    let sounds = Sounds {
        microphone,
        computer,
    };
    let (id, ready) = recorded::prepare(rect, true, sounds, Faults::default())
        .map_err(|refused| refused.to_string())?;
    if let Err(err) = engine().begin() {
        let _ = recorded::cancel();
        return Err(format!("The recording could not start: {err}"));
    }
    // An area too large for a file is recorded smaller, and he is told so at once (3.10).
    let scaled = ready.shape.width + 1 < rect.width || ready.shape.height + 1 < rect.height;
    let bordered = ready
        .border
        .asked
        .as_deref()
        .is_some_and(|said| said.starts_with("denied"));
    if let Ok(mut session) = SESSION.lock() {
        *session = Some(Session {
            id,
            rect,
            sounds,
            asking: None,
            thrown: false,
            word: scaled.then(|| {
                (
                    format!("Recorded at {}x{}", ready.shape.width, ready.shape.height),
                    Instant::now(),
                )
            }),
            last: [Hearing::Off; 2],
            quiet: None,
            quiet_said: false,
            bordered,
        });
    }
    crate::log(&format!(
        "recording {id} begun: {}x{} at desktop {},{}, kept as {}x{}, made ready in {} ms, the microphone {}, the computer's sound {}{}",
        rect.width,
        rect.height,
        rect.x,
        rect.y,
        ready.shape.width,
        ready.shape.height,
        ready.took.as_millis(),
        if microphone { "on" } else { "off" },
        if computer { "on" } else { "off" },
        if bordered {
            ", Windows keeping its border on the screen"
        } else {
            ""
        }
    ));
    super::bar::open(rect);
    // Click rings (Rotem, 2027-01-01), unless Settings has them off.
    if crate::config::click_rings() {
        super::rings::open(rect);
    }
    tray_recording(true);
    let waiting = std::thread::Builder::new()
        .name("recon-recording-end".to_string())
        .spawn(wait_for_the_end);
    if waiting.is_err() {
        crate::log("recording: no thread to wait for its end; Stop still stops it");
    }
    Ok(())
}

/// Waits for the recording to end, however it ends, and then lets the bar go, keeps or
/// throws away what was recorded, and brings Recon forward.
fn wait_for_the_end() {
    let finished = loop {
        if let Some(finished) = recorded::finish(Duration::from_millis(250), keeping) {
            break Some(finished);
        }
        if !running() {
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let ended = SESSION.lock().ok().and_then(|mut session| session.take());
    super::bar::close();
    super::rings::close();
    tray_recording(false);
    let (Some(finished), Some(session)) = (finished, ended) else {
        return;
    };
    if session.thrown {
        crate::log(&format!(
            "recording {} thrown away, nothing of it kept",
            finished.id
        ));
        return;
    }
    // Recon is on its way out: nothing comes forward, and the recording is in its place
    // at the next start.
    if finished.ended.why == Why::Quit {
        return;
    }
    // The recorder's own words for an end are whole sentences; only what they leave out
    // is added.
    let mut line = match (
        &finished.document,
        &finished.ended.outcome,
        &finished.ended.why,
    ) {
        (Err(err), _, _) => Some(format!("The recording was NOT KEPT: {err}")),
        (Ok(Some(_)), _, Why::Stopped) => None,
        (Ok(Some(_)), _, why) => Some(why.to_string()),
        (Ok(None), Outcome::Left { .. }, Why::ShuttingDown) => Some(Why::ShuttingDown.to_string()),
        (Ok(None), Outcome::Left { .. }, why) => Some(format!(
            "{why} Its file could not be closed; it is brought back the next time Recon starts."
        )),
        (Ok(None), _, Why::Stopped) => {
            Some("Nothing was recorded: it was stopped before its first picture.".to_string())
        }
        (Ok(None), _, why) => Some(format!("Nothing was recorded. {why}")),
    };
    if session.bordered && line.is_none() && !BORDER_SAID.swap(true, Ordering::SeqCst) {
        line = Some(BORDER.to_string());
    }
    let at_stop = matches!(
        (&finished.document, &finished.ended.why),
        (Ok(Some(_)), Why::Stopped)
    );
    after_end(finished.id, at_stop, line);
}

/// What follows a recording's end: Recon comes forward, with the line the end has to say;
/// and at his own Stop, with the recording kept, it goes onto the clipboard by itself (C16).
/// Recon first, since the copy of a long recording takes a second or more. An end that was
/// not his Stop copies nothing: his clipboard is not written over by something he did not do.
pub fn after_end(id: u64, at_stop: bool, line: Option<String>) {
    if crate::editor::recording_ended(line.clone()) && at_stop {
        crate::editor::recording_copied_at_stop(id, line);
    }
}

/// Whether what the recorder kept becomes a document: not when X was answered with yes.
fn keeping() -> bool {
    !SESSION
        .lock()
        .is_ok_and(|session| session.as_ref().is_some_and(|session| session.thrown))
}

/// Pause, or resume: the button on the bar and the item in the tray.
pub fn toggle_pause() {
    if asking() {
        return;
    }
    let result = match engine().state() {
        State::Recording => engine().pause(),
        State::Paused => engine().resume(),
        _ => Ok(()),
    };
    if let Err(err) = result {
        crate::log(&format!("recording: pause or resume refused: {err}"));
    }
}

/// Stop: the button on the bar and the item in the tray. The file is closed inside the
/// recorder's limit, and the end is taken up by the thread that waits for it.
pub fn stop() {
    if !running() {
        return;
    }
    let stopped = engine().stop();
    crate::log(&format!(
        "recording: Stop answered in {} ms, the file {}",
        stopped.inside.as_millis(),
        match &stopped.closed {
            Ok(()) => "closed".to_string(),
            Err(why) => format!("not closed: {why}"),
        }
    ));
}

/// Recon is being quit with a recording running: it is stopped and kept first, and this
/// returns when it has been, or after a while.
pub fn quit() {
    if !running() {
        return;
    }
    engine().down(Why::Quit);
    let since = Instant::now();
    while running() && since.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    crate::log(&format!(
        "recording: Recon quit while it ran; {} after {} ms",
        if running() {
            "NOT ended"
        } else {
            "ended and kept"
        },
        since.elapsed().as_millis()
    ));
}

fn asking() -> bool {
    SESSION
        .lock()
        .is_ok_and(|session| session.as_ref().is_some_and(|s| s.asking.is_some()))
}

/// X on the bar: the question whether to throw the recording away is put, once, and the
/// recording is paused while it stands (C7).
pub fn ask_to_throw_away() {
    let was_running = engine().state() == State::Recording;
    if let Ok(mut session) = SESSION.lock() {
        let Some(session) = session.as_mut() else {
            return;
        };
        if session.asking.is_some() {
            return;
        }
        session.asking = Some(was_running);
    }
    if was_running {
        let _ = engine().pause();
    }
}

/// The answer to that question. Yes: the recording ends and nothing of it is kept, for
/// good. No: it goes on as it was.
pub fn answer_throw_away(yes: bool) {
    let was_running = {
        let Ok(mut session) = SESSION.lock() else {
            return;
        };
        let Some(session) = session.as_mut() else {
            return;
        };
        let Some(was_running) = session.asking.take() else {
            return;
        };
        session.thrown = yes;
        was_running
    };
    if yes {
        stop();
    } else if was_running {
        let _ = engine().resume();
    }
}

/// One of the two sound switches on the bar, thrown: remembered, and listened to or not
/// from this moment.
pub fn switch_sound(source: Source) {
    let sounds = {
        let Ok(mut session) = SESSION.lock() else {
            return;
        };
        let Some(session) = session.as_mut() else {
            return;
        };
        match source {
            Source::Microphone => {
                session.sounds.microphone = !session.sounds.microphone;
                session.quiet = None;
            }
            Source::Computer => session.sounds.computer = !session.sounds.computer,
        }
        session.sounds
    };
    if let Err(err) = engine().sounds(sounds) {
        crate::log(&format!("recording: the sound switch was refused: {err}"));
    }
    if let Err(err) = crate::config::save_recording_sounds(sounds.microphone, sounds.computer) {
        crate::log(&format!("recording: the sound switches NOT saved: {err}"));
    }
}

/// Whether a source that is switched on cannot be had.
fn gone(hearing: Hearing) -> bool {
    matches!(
        hearing,
        Hearing::Absent | Hearing::Busy | Hearing::Blocked | Hearing::Unread
    )
}

/// What the bar shows now; none when no recording is being made.
pub fn shown() -> Option<Shown> {
    let state = engine().state();
    let mut heard = engine().heard();
    let planted = GONE.load(Ordering::SeqCst);
    if planted {
        heard[0] = (Hearing::Absent, 0.0);
    }
    let pictures = engine().pictures();
    let mut session = SESSION.lock().ok()?;
    let session = session.as_mut()?;
    // A sound that is switched on and cannot be had is said once, when it goes (C5).
    for (n, name) in [(0, "The microphone"), (1, "The computer's sound")] {
        let now = heard[n].0;
        if gone(now) && !gone(session.last[n]) {
            session.word = Some((format!("{name}: {now}"), Instant::now()));
        }
        session.last[n] = now;
    }
    // A microphone that is on, open, and giving nothing at all (C9).
    let silent = session.sounds.microphone
        && heard[0].0 == Hearing::Live
        && heard[0].1 < NOTHING
        && state == State::Recording;
    if !silent {
        session.quiet = None;
    } else if !session.quiet_said {
        let since = *session.quiet.get_or_insert_with(Instant::now);
        if since.elapsed() >= QUIET {
            session.quiet_said = true;
            session.word = Some(("No sound from the microphone".to_string(), Instant::now()));
        }
    }
    if session
        .word
        .as_ref()
        .is_some_and(|(_, since)| since.elapsed() > WORD)
    {
        session.word = None;
    }
    let sound = |on: bool, (hearing, level): (Hearing, f32)| Sound {
        on,
        missing: on && gone(hearing),
        level: if on { level.clamp(0.0, 1.0) } else { 0.0 },
    };
    Some(Shown {
        rect: session.rect,
        seconds: pictures / super::FPS,
        paused: state == State::Paused,
        ending: !matches!(state, State::Recording | State::Paused),
        asking: session.asking.is_some(),
        word: session.word.as_ref().map(|(word, _)| word.clone()),
        microphone: sound(session.sounds.microphone || planted, heard[0]),
        computer: sound(session.sounds.computer, heard[1]),
    })
}

/// The recording's number, for the checks.
pub fn id() -> Option<u64> {
    SESSION.lock().ok()?.as_ref().map(|session| session.id)
}
