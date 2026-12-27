//! S5.3's part (b): the real screen into a file, held against what the screen showed.
//!
//! `--video-screen <file>` puts the made picture of `synthetic.rs` in a window on top of
//! everything for sixteen seconds: it counts thirty a second for four, stands still for eight,
//! and goes on. That part of the screen is recorded as a recording will be, the newest frame
//! at every tick or the one before again, and the file is read back. The window takes no focus.
//! The pointer is moved only when it stands on the window, and put back.

use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use super::boxes::{Kind, Walk};
use super::frames::{Area, Border, Frames, Options};
use super::frames_check::{pump, wait, Marker, PointerBack};
use super::judge::{Found, Still, Tally, Truth};
use super::media::Media;
use super::path::{Card, Container, Converter, Encoder, Shape, Writer, STEPS};
use super::reader::Reader;
use super::synthetic::{sound, sound_at, standing, Synthetic, CHANNELS, STANDS};
use crate::capture::coords::DesktopRect;

/// Where the window stands from its display's corner: on odd places, which a cut rounded to
/// even ones would miss.
const PLACE: (i32, i32) = (241, 203);
const SIZE: (u32, u32) = (1280, 720);
const SECONDS: u32 = 16;

/// How long after the window shows a picture the recorder takes the screen's newest frame:
/// late enough for a frame of it to have come, early enough for the next not to be shown yet.
const AFTER: Duration = Duration::from_millis(25);

/// How long the first frame may take before the display is said to deliver none (3.4).
const PATIENCE: Duration = Duration::from_secs(3);

pub fn run(file: &Path) -> i32 {
    let mut tally = Tally::default();
    match Media::start() {
        Ok(media) => {
            for step in [record, judge] {
                if let Err(err) = step(file, &media, &mut tally) {
                    tally.check(false, &err);
                    break;
                }
            }
            // A thread that has captured never leaves COM (the plan's 3.2).
            std::mem::forget(media);
        }
        Err(why) => tally.check(false, &why.to_string()),
    }
    tally.code()
}

/// Waits for a moment, with the windows of this thread kept alive.
pub(super) fn until(moment: Instant) {
    while let Some(left) = moment.checked_duration_since(Instant::now()) {
        pump();
        std::thread::sleep(left.min(Duration::from_millis(2)));
    }
}

fn record(file: &Path, media: &Media, tally: &mut Tally) -> Result<(), String> {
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
        width: SIZE.0,
        height: SIZE.1,
    };
    let area = Area::of(rect)?;
    let shape = Shape::of(SIZE.0, SIZE.1);
    let mut source = Synthetic::new(SIZE.0, SIZE.1, false).ok_or("a picture for the window")?;
    let (card, _) = Card::open_for(media, area.display)?;
    let converter = Converter::new(&card, SIZE, shape)?;
    let writer = Writer::create(
        &card,
        file,
        shape,
        Container::Ordinary,
        STEPS,
        Encoder::of(shape),
    )?;

    let mut at = POINT::default();
    let on_the_window = unsafe { GetCursorPos(&mut at) }.is_ok()
        && (rect.x..rect.x + SIZE.0 as i32 + 1).contains(&at.x)
        && (rect.y..rect.y + SIZE.1 as i32 + 1).contains(&at.y);
    let _back = on_the_window.then(|| {
        let back = PointerBack::now();
        let _ = unsafe { SetCursorPos(rect.x - 60, rect.y - 60) };
        back
    });
    let window = Marker::show(rect, (48, 48, 48), false, false)?;
    window.paint(source.frame(0));
    wait(200, || {});
    let frames = Frames::start(
        &card,
        &area,
        Options {
            pointer: true,
            border: Border::AskedOff,
        },
    )?;
    let since = Instant::now();
    while frames.newest().1 == 0 {
        if since.elapsed() > PATIENCE {
            return Err("the display delivers no frames".to_string());
        }
        wait(2, || {});
    }

    let total = SECONDS * shape.rate;
    let epoch = Instant::now();
    let tick = |n: u32| epoch + Duration::from_secs_f64(f64::from(n) / f64::from(shape.rate));
    let mut last = None;
    let mut seen = 0;
    let (mut again, mut again_while_still) = (0, 0);
    let (mut latest, mut longest) = (Duration::ZERO, Duration::ZERO);
    let mut pcm = Vec::new();
    for n in 0..total {
        until(tick(n));
        let number = standing(n, shape.rate);
        let still = n > 0 && number == standing(n - 1, shape.rate);
        if n > 0 && !still {
            window.paint(source.frame(number));
        }
        until(tick(n) + AFTER);
        latest = latest.max((tick(n) + AFTER).elapsed());
        let handing = Instant::now();
        let (picture, come) = frames.newest();
        let sample = match &last {
            Some(first) if come == seen => {
                again += 1;
                again_while_still += u32::from(still);
                converter.again(first, n)?
            }
            _ => {
                let converted = converter.convert(picture, n)?;
                last = Some(converted.clone());
                seen = come;
                converted
            }
        };
        writer.picture(&sample)?;
        longest = longest.max(handing.elapsed());
        let (from, to) = (sound_at(n, shape.rate), sound_at(n + 1, shape.rate));
        pcm.resize((to - from) as usize * CHANNELS, 0);
        sound(from, &mut pcm);
        writer.sound(from, &pcm)?;
    }
    let fed = epoch.elapsed().as_secs_f64();
    drop(frames);
    drop(window);
    writer.finish()?;
    println!(
        "recorded: {} by {} of the screen, {total} pictures; {again} of them the same texture again, since no frame had come, {again_while_still} of those while the window stood still",
        SIZE.0, SIZE.1
    );
    let a_second = f64::from(total) / fed;
    tally.check(
        (a_second - f64::from(shape.rate)).abs() <= 1.0,
        &format!(
            "fed by the clock: {total} pictures in {fed:.2} s, {a_second:.2} a second; the latest {:.1} ms after its tick; a picture took {:.1} ms at the most to convert and hand over",
            latest.as_secs_f64() * 1000.0,
            longest.as_secs_f64() * 1000.0
        ),
    );
    Ok(())
}

fn judge(file: &Path, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let shape = Shape::of(SIZE.0, SIZE.1);
    let truth = Truth::of(SIZE, (shape.width, shape.height)).ok_or("a picture to judge by")?;
    let walk = Walk::of(file)?;
    let track = walk.track(Kind::Pictures).ok_or("a track of pictures")?;
    let reader = Reader::open(media, file)?;
    let stands_at = standing(5 * shape.rate, shape.rate);
    let (mut count, mut before) = (0u32, None);
    let (mut wrong, mut late, mut repeats, mut skips) = (0u32, 0u32, 0u32, 0u32);
    let mut first_wrong = None;
    let mut found = Found::default();
    let mut stretch = Still::default();
    while let Some(picture) = reader.picture()? {
        let held = picture.held;
        let shown = standing(count, shape.rate);
        // The window's picture of this moment, or the one before it at the oldest.
        let earlier = standing(count.saturating_sub(1), shape.rate);
        let number = truth.number(&held);
        let backwards = number.zip(before).is_some_and(|(now, then)| now < then);
        if backwards || (number != Some(shown) && number != Some(earlier)) {
            wrong += 1;
            first_wrong.get_or_insert((count, number, shown));
        }
        late += u32::from(number != Some(shown) && number == Some(earlier));
        if let Some((now, then)) = number.zip(before) {
            repeats += u32::from(now == then && shown != earlier);
            skips += u32::from(now > then + 1);
        }
        before = number;
        if count.is_multiple_of(shape.rate / 2) {
            found.look(&truth, &held);
        }
        if number == Some(stands_at) {
            let key = track.samples.get(count as usize).is_some_and(|s| s.key);
            stretch.add(held, key);
        }
        count += 1;
    }
    tally.check(
        count == SECONDS * shape.rate,
        &format!(
            "every tick is a picture in the file: {count} for {}",
            SECONDS * shape.rate
        ),
    );
    tally.check(
        wrong == 0,
        &match first_wrong {
            None => "every picture shows what the window showed at its moment, or one picture earlier at the most, and none goes back".to_string(),
            Some((at, number, shown)) => format!("every picture shows what the window showed at its moment: {wrong} do not, the first at {at}, which says {number:?} for {shown}"),
        },
    );
    tally.check(
        repeats.max(skips) * shape.rate <= count,
        &format!(
            "while it counts, it advances by one from picture to picture: {repeats} repeated and {skips} skipped, and {late} pictures one behind the window"
        ),
    );
    // The picture it stops on is there once for its own tick, and then for eight seconds.
    stretch.say(STANDS * shape.rate + 1, tally);
    found.say(tally);
    Ok(())
}
