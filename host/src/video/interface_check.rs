//! S5.11's check: a recording a person makes, from the release to Stop, with no person.
//!
//! `--video-interface <folder>` starts a recording of the window that counts
//! (`engine_check.rs`) as the release with Ctrl counting does, and holds the outline, the
//! bar and what they do to what the plan's 3.10 says: the bar's place, Windows' own answer
//! to keeping it out of screen copies, the time that stands still through a pause, the bar
//! dragged aside and staying there, the question X puts and both its answers, a sound
//! switched on and off while it runs, the notice when the microphone goes, Stop, and the
//! picture the file holds where the bar lay. The bar is pressed with messages sent to its
//! window, never with the mouse.
//!
//! It stands on the screen for half a minute: the small window in the bottom left corner
//! and the bar. The microphone is never opened. The computer's sound is listened to for a
//! second, and the recording that holds it is deleted with everything else of this check's.
//!
//! `--broken shown` leaves the bar and the notice unasked for the keep-out flag, and the
//! check must fail.
//! `--only looks` shows nothing: it writes the bar's states as one picture, for a person.

use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowDisplayAffinity, GetWindowLongPtrW, IsWindow, PostMessageW,
    GWL_EXSTYLE, WDA_EXCLUDEFROMCAPTURE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WS_EX_NOACTIVATE, WS_EX_TOPMOST,
};

use super::bar::{self, Control, Status};
use super::engine::{engine, State};
use super::engine_check::Scene;
use super::judge::Tally;
use super::listen::Hearing;
use super::recorded;
use super::saver;
use super::session;
use crate::store;

/// The bar's blue and the outline's, as the file would hold them if they were in it, and
/// how far a pixel may stand from one and still be it: the encoder moves a flat colour a
/// little, never this far.
const PILL: [u8; 3] = [0x2D, 0x41, 0xD7];
const OUTLINE: [u8; 3] = [0x00, 0xB9, 0xF7];
const NEAR: i32 = 40;

fn near(pixel: &[u8], colour: [u8; 3]) -> bool {
    (0..3).all(|c| (i32::from(pixel[c]) - i32::from(colour[c])).abs() <= NEAR)
}

fn lparam(x: i32, y: i32) -> LPARAM {
    LPARAM(((y as u16 as isize) << 16) | (x as u16 as isize))
}

fn send(hwnd: isize, message: u32, x: i32, y: i32) {
    let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), message, WPARAM(0), lparam(x, y)) };
}

/// The bar as it stands, or the reason there is none.
fn bar_now() -> Result<Status, String> {
    bar::status().ok_or_else(|| "the bar is not up".to_string())
}

/// A press and a release on one of the bar's controls, as messages to its window.
fn press(scene: &mut Scene, control: Control) -> Result<(), String> {
    let status = bar_now()?;
    let (_, (x, y, w, h)) = status
        .controls
        .iter()
        .find(|(one, _)| *one == control)
        .ok_or_else(|| format!("the bar has no {control:?} to press"))?;
    send(status.hwnd, WM_LBUTTONDOWN, x + w / 2, y + h / 2);
    send(status.hwnd, WM_LBUTTONUP, x + w / 2, y + h / 2);
    scene.play(0.5);
    Ok(())
}

/// Plays the window until `done`, or for so long at the most. Says whether it was done.
fn until(scene: &mut Scene, seconds: f64, done: impl Fn() -> bool) -> bool {
    let limit = Instant::now() + Duration::from_secs_f64(seconds);
    while Instant::now() < limit {
        if done() {
            return true;
        }
        scene.play(0.1);
    }
    done()
}

pub fn run(folder: &Path, only: Option<&str>, broken: Option<&str>) -> i32 {
    let mut tally = Tally::default();
    if let Err(err) = std::fs::create_dir_all(folder) {
        tally.check(false, &format!("{}: {err}", folder.display()));
        return tally.code();
    }
    if only.is_none() || only == Some("looks") {
        match looks(folder) {
            Ok(line) => tally.check(true, &line),
            Err(err) => tally.check(false, &err),
        }
    }
    if only.is_none() || only == Some("session") {
        if saver::running() {
            tally.check(
                false,
                "a screen saver is on the screen, so nothing can be recorded and judged",
            );
            return tally.code();
        }
        if broken == Some("shown") {
            println!("=== planted: the bar is not asked to be kept out of screen copies");
            bar::plant_shown();
        }
        let result = whole(folder, &mut tally);
        // Whatever happened, nothing of his screen or of his computer's sound stays.
        if session::running() {
            session::stop();
            std::thread::sleep(Duration::from_secs(2));
        }
        let data = folder.join("data");
        let _ = std::fs::remove_dir_all(&data);
        if let Err(err) = result {
            tally.check(false, &err);
        }
        tally.check(
            !data.exists(),
            "nothing recorded by this check is left on the disk",
        );
    }
    tally.code()
}

/// The bar's states as one picture, since no copy of the screen holds the bar.
fn looks(folder: &Path) -> Result<String, String> {
    let mut written = Vec::new();
    for scale in [100, 150] {
        let (rgba, width, height) =
            bar::looks(scale).ok_or("the bar's pictures could not be drawn")?;
        let file = folder.join(format!("bar-looks-{scale}.png"));
        image::RgbaImage::from_raw(width, height, rgba)
            .ok_or("the bar's pictures are not a picture")?
            .save(&file)
            .map_err(|err| format!("{}: {err}", file.display()))?;
        written.push(format!("{width}x{height} at {scale}%"));
    }
    Ok(format!(
        "the bar's states are drawn for a person to look at: {}, in {}",
        written.join(" and "),
        folder.display()
    ))
}

fn whole(folder: &Path, tally: &mut Tally) -> Result<(), String> {
    let data = folder.join("data");
    let _ = std::fs::remove_dir_all(&data);
    let root = data.join("Local").join("Recon").join("documents");
    std::fs::create_dir_all(&root).map_err(|err| format!("{}: {err}", root.display()))?;
    store::set_root(root);
    recorded::clear();
    crate::config::set_path(data.join("recon.json"));
    // Both sounds off, as a person left the switches: the microphone is never opened here.
    crate::config::save_recording_sounds(false, false)?;
    crate::editor::load_store();
    crate::editor::wait_store_loaded();

    println!("=== the release: the outline and the bar");
    let mut scene = Scene::open()?;
    scene.play(0.4);
    let front = unsafe { GetForegroundWindow() }.0 as isize;
    session::start(scene.rect)?;
    let id = session::id().ok_or("the recording has no number")?;
    scene.play(1.2);
    let status = bar_now()?;
    let hwnd = HWND(status.hwnd as *mut _);
    let mut affinity = 0u32;
    let asked = unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) }.is_ok();
    tally.check(
        status.kept_out && asked && affinity == WDA_EXCLUDEFROMCAPTURE.0,
        &format!(
            "Windows was asked to keep the bar out of screen copies and says it does: the ask answered {}, Windows' own word for the window {affinity} where kept out is {}",
            if status.kept_out { "yes" } else { "NO" },
            WDA_EXCLUDEFROMCAPTURE.0
        ),
    );
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    tally.check(
        style & WS_EX_NOACTIVATE.0 != 0 && style & WS_EX_TOPMOST.0 != 0,
        "the bar is a window that stays on top and takes no focus when pressed",
    );
    let (work, scale) = bar::work_area(scene.rect).ok_or("the area is on no display")?;
    let rise = crate::magnifier::scaled(24, scale);
    let (x, y, w, h) = status.rect;
    let middle = work.x + work.width as i32 / 2;
    tally.check(
        (x + w / 2 - middle).abs() <= 1 && y + h == work.y + work.height as i32 - rise,
        &format!(
            "the bar is in the bottom middle of the display, above the taskbar: {w}x{h} at {x},{y}, its middle {} from the display's and its foot {rise} px over the taskbar",
            x + w / 2 - middle
        ),
    );
    let area = scene.rect;
    let (right, bottom) = (area.x + area.width as i32, area.y + area.height as i32);
    let clear = |side: &crate::capture::coords::DesktopRect| {
        side.x + side.width as i32 <= area.x
            || side.x >= right
            || side.y + side.height as i32 <= area.y
            || side.y >= bottom
    };
    let up = status.outline.iter().filter(|(_, up)| *up).count();
    let inside = status
        .outline
        .iter()
        .filter(|(side, _)| !clear(side))
        .count();
    tally.check(
        up == 4,
        &format!(
            "the outline is up on all four sides of the area, {} of them outside it and {inside} on its own edge, where the display has no room",
            4 - inside
        ),
    );
    tally.check(
        session::start(scene.rect).is_err() && session::id() == Some(id),
        "a recording never starts while one runs: a second release is refused and the first goes on",
    );

    println!("=== the time, and a pause");
    let before = engine().pictures();
    scene.play(1.0);
    let ran = engine().pictures() - before;
    tally.check(
        (24..=36).contains(&ran),
        &format!("the time runs: {ran} pictures in a second of this check's clock"),
    );
    press(&mut scene, Control::Pause)?;
    let paused = engine().state() == State::Paused;
    let stood = engine().pictures();
    scene.play(1.5);
    let moved = engine().pictures() - stood;
    let shown = session::shown().ok_or("nothing is shown")?;
    tally.check(
        paused && moved == 0 && shown.paused,
        &format!(
            "Pause on the bar pauses, and the time stands still: {moved} pictures in a second and a half, the bar showing {}",
            bar::clock(shown.seconds)
        ),
    );
    press(&mut scene, Control::Pause)?;
    let again = engine().pictures();
    scene.play(1.0);
    tally.check(
        engine().state() == State::Recording && engine().pictures() > again + 20,
        &format!(
            "the same button resumes: {} pictures in the next second",
            engine().pictures() - again
        ),
    );

    println!("=== dragged aside, over the area");
    let status = bar_now()?;
    let hold = (10, status.rect.3 / 2);
    let target = (area.x + 30, area.y + 110);
    send(status.hwnd, WM_LBUTTONDOWN, hold.0, hold.1);
    send(
        status.hwnd,
        WM_MOUSEMOVE,
        hold.0 + target.0 - status.rect.0,
        hold.1 + target.1 - status.rect.1,
    );
    scene.play(0.3);
    send(status.hwnd, WM_LBUTTONUP, hold.0, hold.1);
    scene.play(1.0);
    let dragged = bar_now()?;
    tally.check(
        (dragged.rect.0, dragged.rect.1) == target,
        &format!(
            "held by its own body the bar goes where it is dragged and stays there: put at {},{} and found at {},{} a second later",
            target.0, target.1, dragged.rect.0, dragged.rect.1
        ),
    );
    // The moment a picture is taken from, with the bar lying over the area.
    let under_the_bar = f64::from(engine().pictures()) / f64::from(super::FPS) - 0.3;

    println!("=== X, and both its answers");
    press(&mut scene, Control::Throw)?;
    let asking = session::shown().is_some_and(|shown| shown.asking);
    let held = engine().state() == State::Paused;
    let answers: Vec<Control> = bar_now()?.controls.iter().map(|c| c.0).collect();
    tally.check(
        asking && held && answers == [Control::Yes, Control::No],
        &format!(
            "X asks once whether to throw the recording away and pauses it meanwhile: the bar holds {answers:?}"
        ),
    );
    press(&mut scene, Control::No)?;
    scene.play(0.5);
    tally.check(
        session::shown().is_some_and(|shown| !shown.asking)
            && engine().state() == State::Recording
            && session::running(),
        "Keep answers no: the recording goes on as it was",
    );

    println!("=== a sound switched on and off while it runs");
    let off = engine().heard();
    press(&mut scene, Control::Computer)?;
    let opened = until(&mut scene, 4.0, || engine().heard()[1].0 == Hearing::Live);
    let on = crate::config::recording_sounds();
    press(&mut scene, Control::Computer)?;
    let closed = until(&mut scene, 3.0, || engine().heard()[1].0 == Hearing::Off);
    let after = crate::config::recording_sounds();
    tally.check(
        off[1].0 == Hearing::Off && opened && closed && on == (false, true) && after == (false, false),
        &format!(
            "the computer's sound is listened to from the moment its switch goes on, not at all once it goes off, and the switch is remembered: before {}, on {}, off {}; the settings file said {on:?} then {after:?}",
            off[1].0,
            if opened { "heard" } else { "NOT heard" },
            if closed { "let go" } else { "NOT let go" }
        ),
    );
    tally.check(
        off[0].0 == Hearing::Off && engine().heard()[0].0 == Hearing::Off,
        "the microphone, switched off, was never opened",
    );

    println!("=== the microphone goes in the middle");
    // Stood in for: no device is touched, and the microphone stays unopened.
    session::plant_microphone_gone(true);
    scene.play(0.7);
    let word = session::shown().and_then(|shown| shown.word);
    let notice = bar_now()?.notice;
    let placed = notice.is_some_and(|(_, (x, y, w, h))| {
        x + w == work.x + work.width as i32 - rise && y + h == work.y + work.height as i32 - rise
    });
    let mut said = 0u32;
    let kept = notice.is_some_and(|(window, _)| {
        unsafe { GetWindowDisplayAffinity(HWND(window as *mut _), &mut said) }.is_ok()
            && said == WDA_EXCLUDEFROMCAPTURE.0
    });
    tally.check(
        placed && kept && word.as_deref() == Some("The microphone: No device"),
        &format!(
            "the microphone gone, the bar says so and a notice of Recon's own comes up in the bottom right, kept out of screen copies: the bar's word {word:?}, the notice at {:?}, Windows' own word for it {said}",
            notice.map(|(_, rect)| rect)
        ),
    );
    session::plant_microphone_gone(false);
    scene.play(0.7);
    let back = bar_now()?.notice.is_none();
    session::plant_microphone_gone(true);
    scene.play(0.7);
    let again = bar_now()?.notice;
    if let Some((window, (_, _, w, h))) = again {
        send(window, WM_LBUTTONDOWN, w / 2, h / 2);
        send(window, WM_LBUTTONUP, w / 2, h / 2);
    }
    scene.play(0.7);
    let away = bar_now()?.notice.is_none()
        && session::shown().is_some_and(|shown| shown.microphone.missing);
    session::plant_microphone_gone(false);
    scene.play(0.4);
    tally.check(
        back && again.is_some() && away,
        &format!(
            "the notice goes when the microphone is back, comes again when it goes again, and a press puts it away while the microphone is still gone: gone at its return {back}, up again {}, pressed away {away}",
            again.is_some()
        ),
    );

    println!("=== Stop");
    let front_now = unsafe { GetForegroundWindow() }.0 as isize;
    tally.check(
        front_now == front,
        "through all of it the window in front stayed the one that was in front before the release",
    );
    let pictures = engine().pictures();
    press(&mut scene, Control::Stop)?;
    let ended = until(&mut scene, 15.0, || !session::running());
    scene.play(0.5);
    let gone = bar::status().is_none() && !unsafe { IsWindow(Some(hwnd)) }.as_bool();
    tally.check(
        ended && gone,
        &format!(
            "Stop on the bar ends the recording and the bar and the outline go: ended {ended}, gone {gone}"
        ),
    );
    let made = recorded::get(id).ok_or("the recording is no document")?;
    tally.check(
        made.pictures.abs_diff(pictures) <= 3 && made.file.is_file(),
        &format!(
            "it is a document: {} pictures and {:.2} s, where the bar last counted {pictures}",
            made.pictures, made.seconds
        ),
    );

    println!("=== what the file holds where the bar and the outline lay");
    let frame = recorded::frame(id, under_the_bar.max(0.0), false)?;
    let at = |x: u32, y: u32| {
        let i = ((y * frame.width + x) * 4) as usize;
        &frame.rgba[i..i + 4]
    };
    let (bx, by) = ((target.0 - area.x) as u32, (target.1 - area.y) as u32);
    let (bw, bh) = (
        (dragged.rect.2 as u32).min(frame.width - bx),
        (dragged.rect.3 as u32).min(frame.height - by),
    );
    let mut blue = 0;
    for y in by..by + bh {
        for x in bx..bx + bw {
            blue += u32::from(near(at(x, y), PILL));
        }
    }
    let share = f64::from(blue) / f64::from(bw * bh) * 100.0;
    tally.check(
        share < 2.0,
        &format!(
            "the bar is not in the file: where it lay over the area, {bw}x{bh} at {bx},{by} of picture {}, {share:.1}% of the pixels are its blue, where the bar itself is over 60%",
            frame.picture
        ),
    );
    let mut edge = (0, 0);
    for y in 0..frame.height {
        for x in [0, 1, frame.width - 2, frame.width - 1] {
            edge.0 += u32::from(near(at(x, y), OUTLINE));
            edge.1 += 1;
        }
    }
    for x in 0..frame.width {
        for y in [0, 1, frame.height - 2, frame.height - 1] {
            edge.0 += u32::from(near(at(x, y), OUTLINE));
            edge.1 += 1;
        }
    }
    tally.check(
        edge.0 * 50 < edge.1,
        &format!(
            "the outline is not in the file: {} of the {} pixels on the picture's own edge are its blue",
            edge.0, edge.1
        ),
    );

    println!("=== X answered with yes");
    session::start(scene.rect)?;
    let thrown = session::id().ok_or("the second recording has no number")?;
    let dir = store::folder(thrown)?;
    scene.play(1.5);
    let written = dir.is_dir();
    press(&mut scene, Control::Throw)?;
    press(&mut scene, Control::Yes)?;
    let ended = until(&mut scene, 15.0, || !session::running());
    scene.play(0.5);
    tally.check(
        written && ended && recorded::get(thrown).is_none() && !dir.exists(),
        &format!(
            "Throw away answers yes, and the recording is gone for good: its folder was there while it ran ({written}), and after it there is no document and no folder ({})",
            !dir.exists()
        ),
    );
    tally.check(
        recorded::get(id).is_some(),
        "the recording kept before it is still there",
    );
    drop(scene);
    Ok(())
}
