//! S5.13's `--video-trim <folder>`: the exact cut, held against the recording it was cut
//! from. No screen is recorded and nothing is shown: a recording of made pictures, each of
//! which says its own number, is written the way a recording goes, cut between two pictures
//! that no player can start from, and the cut is read back picture by picture.
//!
//! `--broken` judges the cut as if it began one picture early, so the lines that would
//! notice a cut one picture off are seen to fail. `--size 3840x1080 --seconds 120` cuts one
//! recording of that size and length in place of the two, for how long a cut takes.

use std::path::Path;

use super::boxes::Walk;
use super::check::{write, Wanted};
use super::cut;
use super::judge::{Tally, Truth};
use super::media::Media;
use super::path::Shape;
use super::reader::Reader;
use super::still::Index;
use super::synthetic::{flashes, RATE};

pub fn run(folder: &Path, broken: bool, timed: Option<((u32, u32), u32)>) -> i32 {
    let mut tally = Tally::default();
    let cases = match timed {
        // All of it but its first three seconds and its last two and a half.
        Some((area, seconds)) => vec![(area, seconds, 97, (seconds * 30) as usize - 78)],
        // The card's encoder, on a size a decoder pads; then Windows' own, on a small one.
        None => vec![((1920, 1080), 12, 97, 282), ((320, 200), 8, 41, 170)],
    };
    for (area, seconds, first, last) in cases {
        println!("--- {}x{}", area.0, area.1);
        if let Err(err) = one(folder, area, seconds, first, last, broken, &mut tally) {
            tally.check(false, &err);
        }
    }
    tally.code()
}

/// Where every click begins, by the whole second it belongs to and how many samples after
/// that second it is, a file's sound being counted on from sample `from` of its recording.
fn clicks(reader: &Reader, from: i64) -> Result<(Vec<(i64, i64)>, usize), String> {
    let (begins, left) = reader.sound()?;
    let mut heard = Vec::new();
    let mut at = 0;
    while let Some(found) = left[at..].iter().position(|s| s.unsigned_abs() > 8_000) {
        let place = (at + found) as i64 + begins * i64::from(RATE) / 10_000_000 + from;
        let second = (place + i64::from(RATE) / 2) / i64::from(RATE);
        heard.push((second, place - second * i64::from(RATE)));
        at = (at + found + RATE as usize / 2).min(left.len());
    }
    Ok((heard, left.len()))
}

fn one(
    folder: &Path,
    area: (u32, u32),
    seconds: u32,
    first: usize,
    last: usize,
    broken: bool,
    tally: &mut Tally,
) -> Result<(), String> {
    let dir = folder.join(format!("{}x{}", area.0, area.1));
    std::fs::create_dir_all(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let (whole, into) = (dir.join("recording.mp4"), dir.join("cut.mp4"));
    for file in [&whole, &into] {
        let _ = std::fs::remove_file(file);
    }
    let mut wanted = Wanted::plain(whole.clone(), area);
    wanted.seconds = seconds;
    write(&wanted, tally)?;

    let rate = Shape::of(area.0, area.1).rate;
    let media = Media::start().map_err(|why| why.to_string())?;
    let index = Index::of(&whole)?;
    let total = last - first + 1;
    tally.check(
        !index.key(first) && last + 1 < index.len() && !index.key(last + 1),
        &format!(
            "the handles stand where no player can start: pictures {first} and {last} of {}, which starts from {:?}",
            index.len(),
            index.keys()
        ),
    );
    let (before, _) = clicks(&Reader::open(&media, &whole)?, 0)?;

    let written = cut::write(&media, &whole, &index, first, last, &into, &|_, _| {})?;
    let whole_bytes = std::fs::metadata(&whole).map_or(0, |file| file.len());
    println!(
        "the cut: {} pictures, {:.3} s, {} bytes, written by {} in {:.2} s, {:.0} pictures a second, {:.1} s for a minute of recording",
        written.pictures,
        written.seconds,
        written.bytes,
        written.encoder,
        written.took.as_secs_f64(),
        f64::from(written.pictures) / written.took.as_secs_f64().max(0.001),
        written.took.as_secs_f64() * 60.0 / written.seconds.max(0.001)
    );
    tally.check(
        written.bytes < whole_bytes && written.pictures as usize == total,
        &format!(
            "the cut is smaller than the recording: {} bytes for {whole_bytes}, {total} pictures for {}",
            written.bytes,
            index.len()
        ),
    );
    tally.check(
        !dir.join("cut.mp4.part").exists() && !dir.join("cut.mp4.tmp").exists(),
        "nothing is left beside the cut of the two files it was written through",
    );

    // What the cut is held against: its own handles, or with --broken one picture early.
    let begins = if broken { first - 1 } else { first } as u32;
    let walk = Walk::of(&into)?;
    tally.check(
        walk.fragments == 0
            && walk
                .tracks
                .iter()
                .all(|track| !track.edited && track.samples.first().is_some_and(|s| s.time == 0)),
        "the cut is an ordinary file: one index, every track from zero, none shifted by an edit list",
    );
    let cut_index = Index::of(&into)?;
    let truth = Truth::of(area, (cut_index.width, cut_index.height))
        .ok_or("the picture is too small to hold a number")?;
    let reader = Reader::open(&media, &into)?;
    let tick = 10_000_000 / (i64::from(rate) * 1000) + 1;
    let (mut count, mut wrong_number, mut wrong_time, mut wrong_flash) = (0u32, 0, 0, 0);
    let (mut opens, mut closes) = (None, None);
    while let Some(picture) = reader.picture()? {
        let number = truth.number(&picture.held);
        if count == 0 {
            opens = number;
        }
        closes = number;
        wrong_number += u32::from(number != Some(begins + count));
        let time = i64::from(count) * 10_000_000 / i64::from(rate);
        wrong_time += u32::from((picture.time - time).abs() > tick);
        wrong_flash += u32::from(truth.flash(&picture.held) != flashes(begins + count, rate));
        count += 1;
    }
    tally.check(
        opens == Some(begins) && closes == Some(begins + total as u32 - 1),
        &format!(
            "the cut's first picture says {opens:?} and its last {closes:?}: the handles' own, {begins} and {}",
            begins + total as u32 - 1
        ),
    );
    tally.check(
        count as usize == total && cut_index.len() == total && wrong_number == 0,
        &format!(
            "every picture between the handles is in the cut, in its order: {count} decode of {total}, {wrong_number} say another number"
        ),
    );
    tally.check(
        wrong_time == 0 && wrong_flash == 0,
        &format!(
            "every picture stands at its own place from zero, {rate} a second, and the square flashes when it did: {wrong_time} and {wrong_flash} do not"
        ),
    );

    let from = i64::from(begins) * i64::from(RATE) / i64::from(rate);
    let (after, samples) = clicks(&reader, from)?;
    let kept: Vec<i64> = (0..i64::from(seconds))
        .filter(|second| (first as i64..=last as i64).contains(&(second * i64::from(rate))))
        .collect();
    tally.check(
        after.iter().map(|&(second, _)| second).collect::<Vec<_>>() == kept,
        &format!(
            "a click for every flash between the handles and no other: heard at seconds {:?} for {kept:?}",
            after.iter().map(|&(second, _)| second).collect::<Vec<_>>()
        ),
    );
    let apart: Vec<(i64, i64, i64)> = after
        .iter()
        .filter_map(|&(second, late)| {
            let was = before.iter().find(|&&(s, _)| s == second)?.1;
            Some((second, was, late))
        })
        .collect();
    let furthest = apart
        .iter()
        .map(|&(_, was, late)| (late - was).abs())
        .max()
        .unwrap_or(i64::MAX);
    let ms = |samples: i64| samples as f64 * 1000.0 / f64::from(RATE);
    tally.check(
        !apart.is_empty() && furthest < i64::from(RATE / rate),
        &format!(
            "every click is within one picture of where the recording has it by its flash: {}; the furthest {:.2} ms off",
            apart
                .iter()
                .map(|&(second, was, late)| format!(
                    "second {second} {:.2} ms after, the recording {:.2}",
                    ms(late),
                    ms(was)
                ))
                .collect::<Vec<_>>()
                .join("; "),
            ms(furthest)
        ),
    );
    let pictures_long = total as i64 * i64::from(RATE) / i64::from(rate);
    tally.check(
        (samples as i64 - pictures_long).abs() <= 2048,
        &format!("the sound runs as long as the pictures: {samples} samples for {pictures_long}"),
    );
    Ok(())
}
