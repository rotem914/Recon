//! The smaller copy's checks (the recording plan's S5.14). No screen is recorded and nothing
//! is shown.
//!
//! `--video-smaller <folder>`: a recording of made pictures, a band of noise in each so that
//! it has weight, is asked to fit sizes on both sides of what it can come to, and every copy
//! is read back picture by picture. `--broken` puts a copy at the recording's own steps in
//! the place of the fitting, whatever the size, so the lines that would notice a copy over
//! its size, or one made where none can be, are seen to fail.
//!
//! `--video-smaller-try <recording> --into <folder> --steps 22-32,28-38 --look 300,900
//! --at 300,200`: a kept recording written again at each pair of steps, and each copy held
//! against the recording: how heavy it came out, how far its pictures are from the
//! recording's, and pieces of some of them as files to look at. It is how the floor was
//! found, and how it is found again.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::boxes::Walk;
use super::check::{write, Wanted};
use super::cut;
use super::judge::{Tally, Truth};
use super::media::Media;
use super::path::{Steps, STEPS};
use super::reader::Reader;
use super::smaller::{self, Fitted, No, FLOOR};
use super::still::{still, Index};

pub fn run(folder: &Path, broken: bool) -> i32 {
    let mut tally = Tally::default();
    // The card's encoder, on a size a decoder pads; then Windows' own, on a small one.
    for (area, seconds, first, last) in [((1920, 1080), 12, 97, 282), ((320, 200), 8, 41, 170)] {
        println!("--- {}x{}", area.0, area.1);
        if let Err(err) = one(folder, area, seconds, first, last, broken, &mut tally) {
            tally.check(false, &err);
        }
    }
    println!("--- the product's own size");
    if let Err(err) = real(folder, broken, &mut tally) {
        tally.check(false, &err);
    }
    tally.code()
}

/// Two seconds of 1920x1080 with noise, which weigh more than the product's 25 MB, asked
/// to fit exactly that.
fn real(folder: &Path, broken: bool, tally: &mut Tally) -> Result<(), String> {
    let dir = folder.join("25mb");
    std::fs::create_dir_all(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    let run = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let whole = dir.join(format!("{run}-recording.mp4"));
    let mut wanted = Wanted::plain(whole.clone(), (1920, 1080));
    wanted.seconds = 2;
    wanted.noisy = true;
    write(&wanted, tally)?;
    let media = Media::start().map_err(|why| why.to_string())?;
    let index = Index::of(&whole)?;
    let all = index.len() - 1;
    let bytes = std::fs::metadata(&whole).map_or(0, |file| file.len());
    let made = Cell::new(0u32);
    let scratch = || -> Result<PathBuf, String> {
        made.set(made.get() + 1);
        Ok(dir.join(format!("{run}-written-{}.mp4", made.get())))
    };
    let fitted = if broken {
        let into = scratch()?;
        cut::write_with(&media, &whole, &index, 0, all, &into, STEPS, &|_, _| {}).map(
            |written| Fitted {
                file: into,
                bytes: written.bytes,
                steps: STEPS,
                passes: 1,
            },
        )?
    } else {
        smaller::fit(
            &media,
            &whole,
            &index,
            0,
            all,
            smaller::rest(bytes, &index, 0, all),
            smaller::LIMIT,
            &scratch,
            &|_| {},
        )
        .map_err(|no| no.to_string())?
    };
    let (count, wrong, ..) = read_back(&media, &fitted.file, (1920, 1080), 0)?;
    tally.check(
        bytes > smaller::LIMIT
            && fitted.bytes <= smaller::LIMIT
            && fitted.steps != STEPS
            && count as usize == index.len()
            && wrong == 0,
        &format!(
            "a recording of {}, over the product's {}, comes to {} bytes, {}, at steps {} in {} passes, every one of its {count} pictures in it",
            smaller::megabytes(bytes),
            smaller::megabytes(smaller::LIMIT),
            fitted.bytes,
            smaller::megabytes(fitted.bytes),
            fitted.steps,
            fitted.passes
        ),
    );
    drop(media);
    for file in [&whole, &fitted.file] {
        let _ = std::fs::remove_file(file);
    }
    Ok(())
}

/// What a copy holds: how many pictures, how many of them say another number than their
/// place asks, the first's and the last's, and whether it is an ordinary file.
type Held = (u32, u32, Option<u32>, Option<u32>, bool);

/// What a copy holds, read back from the file itself.
fn read_back(media: &Media, file: &Path, area: (u32, u32), begins: u32) -> Result<Held, String> {
    let walk = Walk::of(file)?;
    let ordinary = walk.fragments == 0
        && walk
            .tracks
            .iter()
            .all(|track| !track.edited && track.samples.first().is_some_and(|s| s.time == 0));
    let index = Index::of(file)?;
    let truth = Truth::of(area, (index.width, index.height))
        .ok_or("the picture is too small to hold a number")?;
    let reader = Reader::open(media, file)?;
    let (mut count, mut wrong, mut opens, mut closes) = (0u32, 0u32, None, None);
    while let Some(picture) = reader.picture()? {
        let number = truth.number(&picture.held);
        if count == 0 {
            opens = number;
        }
        closes = number;
        wrong += u32::from(number != Some(begins + count));
        count += 1;
    }
    Ok((count, wrong, opens, closes, ordinary))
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
    // Every run's files have names of their own, so nothing a run before left is in the way.
    let run = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let whole = dir.join(format!("{run}-recording.mp4"));
    let mut wanted = Wanted::plain(whole.clone(), area);
    wanted.seconds = seconds;
    wanted.noisy = true;
    write(&wanted, tally)?;

    let media = Media::start().map_err(|why| why.to_string())?;
    let index = Index::of(&whole)?;
    let all = index.len() - 1;
    let bytes = std::fs::metadata(&whole).map_or(0, |file| file.len());
    let rest = smaller::rest(bytes, &index, 0, all);
    let pictures = index.weight(0, all);

    // Every file a fitting writes gets a name of its own here, and is counted.
    let made = Cell::new(0u32);
    let mark = format!("{run}-written-");
    let scratch = || -> Result<PathBuf, String> {
        made.set(made.get() + 1);
        Ok(dir.join(format!("{mark}{}.mp4", made.get())))
    };
    let left = || -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().to_string())
                    .filter(|name| name.starts_with(&mark))
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    };
    // The fitting, or with --broken a copy at the recording's own steps whatever the size.
    let fit = |from: usize, to: usize, rest: u64, limit: u64| -> Result<Fitted, No> {
        if !broken {
            return smaller::fit(
                &media,
                &whole,
                &index,
                from,
                to,
                rest,
                limit,
                &scratch,
                &|_| {},
            );
        }
        let into = scratch().map_err(No::Failed)?;
        cut::write_with(&media, &whole, &index, from, to, &into, STEPS, &|_, _| {})
            .map(|written| Fitted {
                file: into,
                bytes: written.bytes,
                steps: STEPS,
                passes: 1,
            })
            .map_err(No::Failed)
    };
    let name = |fitted: &Fitted| {
        fitted
            .file
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    let said = |outcome: &Result<Fitted, No>| match outcome {
        Ok(fitted) => format!(
            "a copy of {} bytes at steps {} in {} passes",
            fitted.bytes, fitted.steps, fitted.passes
        ),
        Err(no) => format!("refused: {no}"),
    };

    // What the recording comes to at the floor, written apart from any fitting: the truth
    // the fitting's own word for "the smallest" is held against.
    let apart = dir.join(format!("{run}-floor.mp4"));
    let floor = cut::write_with(&media, &whole, &index, 0, all, &apart, FLOOR, &|_, _| {})?;
    println!(
        "the recording: {bytes} bytes, {pictures} of them its pictures; at the floor {} bytes, {:.0} hundredths of it, by {} in {:.2} s, {:.1} s for a minute of recording",
        floor.bytes,
        floor.bytes as f64 * 100.0 / bytes as f64,
        floor.encoder,
        floor.took.as_secs_f64(),
        floor.took.as_secs_f64() * 60.0 / floor.seconds.max(0.001)
    );
    tally.check(
        floor.bytes < bytes * 9 / 10,
        &format!(
            "the floor is lighter than the recording by a tenth at the least: {} bytes for {bytes}",
            floor.bytes
        ),
    );

    // 1. Room and to spare: as it was recorded.
    let roomy = bytes * 12 / 10;
    let as_it_was = fit(0, all, rest, roomy);
    tally.check(
        matches!(&as_it_was, Ok(fitted) if fitted.steps == STEPS && fitted.passes == 1 && fitted.bytes <= roomy),
        &format!(
            "with room to spare it is written once, at the recording's own steps: {}",
            said(&as_it_was)
        ),
    );
    if let Ok(fitted) = &as_it_was {
        let _ = std::fs::remove_file(&fitted.file);
    }

    // 2. Half way between the floor and the recording: a copy that fits, finer than the floor.
    let limit = (floor.bytes + bytes) / 2;
    let before = made.get();
    let middle = fit(0, all, rest, limit);
    match &middle {
        Ok(fitted) => {
            tally.check(
                fitted.bytes <= limit
                    && std::fs::metadata(&fitted.file).is_ok_and(|f| f.len() == fitted.bytes),
                &format!(
                    "asked to fit {limit} bytes, the copy is {} bytes, {:.0} hundredths of the size, at steps {}, in {} passes",
                    fitted.bytes,
                    fitted.bytes as f64 * 100.0 / limit as f64,
                    fitted.steps,
                    fitted.passes
                ),
            );
            tally.check(
                fitted.steps.between > STEPS.between
                    && fitted.steps.between <= FLOOR.between
                    && fitted.steps.key <= FLOOR.key,
                &format!(
                    "its pictures are drawn coarser than the recording's and no coarser than the floor: {} for {} and {}",
                    fitted.steps, STEPS, FLOOR
                ),
            );
            let (count, wrong, opens, closes, ordinary) = read_back(&media, &fitted.file, area, 0)?;
            tally.check(
                count as usize == index.len()
                    && wrong == 0
                    && opens == Some(0)
                    && closes == Some(all as u32),
                &format!(
                    "every picture of the recording is in the copy, in its order, each saying its own number: {count} of {}, {wrong} say another, the first {opens:?} and the last {closes:?}",
                    index.len()
                ),
            );
            tally.check(
                ordinary,
                "the copy is an ordinary file: one index, every track from zero",
            );
            let copy = Index::of(&fitted.file)?;
            tally.check(
                (copy.width, copy.height) == (index.width, index.height)
                    && (copy.length - index.length).abs() < 0.04,
                &format!(
                    "the picture's size and the length are the recording's: {}x{} and {:.3} s for {}x{} and {:.3} s",
                    copy.width, copy.height, copy.length, index.width, index.height, index.length
                ),
            );
            let (was, is) = (
                Reader::open(&media, &whole)?.sound()?,
                Reader::open(&media, &fitted.file)?.sound()?,
            );
            tally.check(
                (was.1.len() as i64 - is.1.len() as i64).abs() <= 2048,
                &format!(
                    "its sound runs as long as the recording's: {} samples for {}",
                    is.1.len(),
                    was.1.len()
                ),
            );
            tally.check(
                left() == vec![name(fitted)] && made.get() - before == fitted.passes,
                &format!(
                    "of the {} files it was written through, the copy alone is left: {:?}",
                    made.get() - before,
                    left()
                ),
            );
            let _ = std::fs::remove_file(&fitted.file);
        }
        Err(no) => tally.check(false, &format!("asked to fit {limit} bytes: {no}")),
    }

    // 3. Exactly what the floor comes to: it fits, at the floor.
    let exact = fit(0, all, rest, floor.bytes);
    tally.check(
        matches!(&exact, Ok(fitted) if fitted.steps == FLOOR && fitted.bytes == floor.bytes),
        &format!(
            "asked to fit exactly what the floor comes to, {} bytes, the copy is the floor's: {}",
            floor.bytes,
            said(&exact)
        ),
    );
    if let Ok(fitted) = &exact {
        let _ = std::fs::remove_file(&fitted.file);
    }

    // 4. One byte less: refused, with the smallest it can be made, and nothing left.
    let short = fit(0, all, rest, floor.bytes - 1);
    tally.check(
        matches!(&short, Err(No::TooLong { from, to, .. }) if *from == floor.bytes && *to == floor.bytes)
            && left().is_empty(),
        &format!(
            "asked to fit one byte less, it is refused, the smallest it can be made said to the byte, and no file is left: {}, {:?}",
            said(&short),
            left()
        ),
    );
    if let Ok(fitted) = &short {
        let _ = std::fs::remove_file(&fitted.file);
    }

    // 5. A size far under anything it can come to: refused before anything is written.
    let before = made.get();
    let tiny = rest + pictures / 10;
    let far = fit(0, all, rest, tiny);
    tally.check(
        matches!(&far, Err(No::TooLong { from, to, .. }) if from < to && *from > tiny)
            && made.get() == before,
        &format!(
            "asked to fit {tiny} bytes, a tenth of its pictures, it is refused with no file written, and told between which two sizes its smallest lies: {}, {} files written",
            said(&far),
            made.get() - before
        ),
    );
    if let Ok(fitted) = &far {
        let _ = std::fs::remove_file(&fitted.file);
    }

    // 6. Trimmed: the kept part alone, made to fit.
    let kept_rest = smaller::rest(bytes, &index, first, last);
    let kept = index.weight(first, last);
    let limit = kept_rest + kept * 3 / 4;
    let trimmed = fit(first, last, kept_rest, limit);
    match &trimmed {
        Ok(fitted) => {
            let (count, wrong, opens, closes, _) =
                read_back(&media, &fitted.file, area, first as u32)?;
            tally.check(
                fitted.bytes <= limit
                    && count as usize == last - first + 1
                    && wrong == 0
                    && opens == Some(first as u32)
                    && closes == Some(last as u32),
                &format!(
                    "trimmed to pictures {first} to {last} and asked to fit {limit} bytes, the copy is {} bytes at steps {} and holds those pictures and no other: {count}, the first saying {opens:?} and the last {closes:?}, {wrong} out of place",
                    fitted.bytes, fitted.steps
                ),
            );
            let _ = std::fs::remove_file(&fitted.file);
        }
        Err(no) => tally.check(
            false,
            &format!("trimmed and asked to fit {limit} bytes: {no}"),
        ),
    }
    tally.check(
        left().is_empty(),
        &format!("nothing a fitting wrote is left in the end: {:?}", left()),
    );
    // The check's own two, which weigh hundreds of megabytes.
    drop(media);
    for file in [&whole, &apart] {
        let _ = std::fs::remove_file(file);
    }
    Ok(())
}

/// How far a copy's pictures are from the recording's, brightness alone, in decibels: the
/// mean over all of them and the worst one, with its number.
fn likeness(media: &Media, recording: &Path, copy: &Path) -> Result<(f64, f64, usize), String> {
    let (one, two) = (Reader::open(media, recording)?, Reader::open(media, copy)?);
    let (mut sum, mut count, mut worst) = (0.0, 0usize, (f64::MAX, 0));
    while let (Some(was), Some(is)) = (one.picture()?, two.picture()?) {
        let apart = was.held.apart(&is.held);
        let pixels: u64 = apart.iter().sum();
        let squares: u64 = apart
            .iter()
            .enumerate()
            .map(|(off, many)| (off * off) as u64 * many)
            .sum();
        let db = if squares == 0 {
            99.0
        } else {
            10.0 * (255.0f64 * 255.0 * pixels as f64 / squares as f64).log10()
        };
        if db < worst.0 {
            worst = (db, count);
        }
        sum += db;
        count += 1;
    }
    Ok((sum / count.max(1) as f64, worst.0, worst.1))
}

/// A piece of picture `n` as a file, at its own size: 960 by 540 from the place given.
fn piece(media: &Media, file: &Path, n: usize, at: (u32, u32), into: &Path) -> Result<(), String> {
    let index = Index::of(file)?;
    let whole = still(media, file, &index, n.min(index.len() - 1))?;
    let (width, height) = (960.min(whole.width), 540.min(whole.height));
    let (x, y) = (
        at.0.min(whole.width - width),
        at.1.min(whole.height - height),
    );
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for row in y..y + height {
        let from = ((row * whole.width + x) * 4) as usize;
        rgba.extend_from_slice(&whole.rgba[from..from + (width * 4) as usize]);
    }
    image::save_buffer(into, &rgba, width, height, image::ColorType::Rgba8)
        .map_err(|err| format!("{}: {err}", into.display()))
}

pub fn try_steps(
    recording: &Path,
    folder: &Path,
    steps: &[Steps],
    look: &[usize],
    at: (u32, u32),
) -> i32 {
    let tried = || -> Result<(), String> {
        std::fs::create_dir_all(folder).map_err(|err| format!("{}: {err}", folder.display()))?;
        let media = Media::start().map_err(|why| why.to_string())?;
        let index = Index::of(recording)?;
        let bytes = std::fs::metadata(recording).map_or(0, |file| file.len());
        println!(
            "the recording: {}x{}, {:.2} s, {} pictures, {} bytes, {:.0} kbit/s in all",
            index.width,
            index.height,
            index.length,
            index.len(),
            bytes,
            bytes as f64 * 8.0 / index.length / 1000.0
        );
        for &n in look {
            piece(
                &media,
                recording,
                n,
                at,
                &folder.join(format!("recording-{n}.png")),
            )?;
        }
        for &steps in std::iter::once(&STEPS).chain(steps) {
            let name = format!("steps-{}-{}", steps.key, steps.between);
            let into = folder.join(format!("{name}.mp4"));
            if into.exists() {
                return Err(format!(
                    "{} is there already: give a folder of its own",
                    into.display()
                ));
            }
            let written = cut::write_with(
                &media,
                recording,
                &index,
                0,
                index.len() - 1,
                &into,
                steps,
                &|_, _| {},
            )?;
            let (mean, worst, where_) = likeness(&media, recording, &into)?;
            println!(
                "{name}: {} bytes, {:.0} kbit/s in all, by {} in {:.1} s; its pictures {:.1} dB from the recording's on average, the worst {:.1} dB at picture {where_}",
                written.bytes,
                written.bytes as f64 * 8.0 / written.seconds / 1000.0,
                written.encoder,
                written.took.as_secs_f64(),
                mean,
                worst
            );
            for &n in look {
                piece(
                    &media,
                    &into,
                    n,
                    at,
                    &folder.join(format!("{name}-{n}.png")),
                )?;
            }
        }
        Ok(())
    };
    match tried() {
        Ok(()) => 0,
        Err(err) => {
            println!("FAIL {err}");
            1
        }
    }
}
