//! The exact cut (the plan's 3.9; step S5.13): the kept part of a trimmed recording, written
//! fresh for a copy, a save or an export.
//!
//! The stored recording is never cut: a trim is two numbers in its document. What leaves is
//! decoded from it picture by picture and encoded anew, so the file that goes out holds
//! nothing outside the handles. A cut that kept the encoder's own pictures could only start
//! on one a player can start from, up to five seconds early, which keeps what he meant to
//! take away.
//!
//! It goes the way a recording goes: the same writer with the same settings, a working file
//! in fragments, and Recon's own kept file made of it (`kept.rs`). So what leaves is laid
//! out as every other recording is: one index at its front, both tracks from zero.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::kept::Working;
use super::media::Media;
use super::path::{Card, Container, Encoder, Shape, Steps, Writer, STEPS};
use super::path::{CHANNELS, RATE};
use super::reader::Reader;
use super::still::Index;

const SECOND: i64 = 10_000_000;

/// How far ahead of the first kept picture the reading starts: by the kept part the sound's
/// decoder has run in, and what it hands back is the sound as the file holds it.
const RUN_IN: i64 = SECOND / 5;

/// What a cut wrote.
#[derive(Clone, Debug)]
pub struct Written {
    pub pictures: u32,
    pub seconds: f64,
    pub bytes: u64,
    /// What compressed the pictures, by the name Windows gives it.
    pub encoder: String,
    pub took: Duration,
}

/// Which tick of a recording's rate a moment is, counted from its first kept picture, when it
/// stands at one: a recording holds a picture at every tick (the plan's 3.4), and one that a
/// later start kept after a crash can have lost some, which leaves the ticks of the rest
/// where they were.
fn tick_at(offset: i64, shape: Shape, within: i64) -> Option<u32> {
    let tick = ((i128::from(offset) * i128::from(shape.rate) + i128::from(SECOND / 2))
        / i128::from(SECOND)) as u32;
    ((shape.time(tick) - offset).abs() <= within).then_some(tick)
}

/// Which sample of the sound a moment is, the nearest one.
fn sample_at(time: i64) -> i64 {
    ((i128::from(time) * i128::from(RATE) + i128::from(SECOND / 2)) / i128::from(SECOND)) as i64
}

/// The two names a cut is written under before it has its own: the working file, and the
/// kept one until it is whole.
fn beside(into: &Path) -> (PathBuf, PathBuf) {
    let named = |ending: &str| {
        let mut name = into.file_name().unwrap_or_default().to_os_string();
        name.push(ending);
        into.with_file_name(name)
    };
    (named(".part"), named(".tmp"))
}

/// The sound of the kept part, read a piece at a time and handed on as far as the pictures
/// have come.
struct Sound<'r, 'm> {
    reader: &'r Reader<'m>,
    /// A piece read and not yet all handed on: the sample it begins at, and its samples.
    piece: Option<(i64, Vec<i16>)>,
    ended: bool,
    /// The next sample to hand on, and the first of the kept part, in the recording's count.
    at: i64,
    first: i64,
}

impl Sound<'_, '_> {
    /// Hands the writer the sound up to sample `until`. Where the recording has none, a gap
    /// or an end that came before its pictures', it is silence: both tracks end together.
    fn feed(&mut self, until: i64, writer: &Writer) -> Result<(), String> {
        while self.at < until {
            if self.piece.is_none() && !self.ended {
                match self.reader.sound_piece()? {
                    Some((time, pcm)) => self.piece = Some((sample_at(time), pcm)),
                    None => self.ended = true,
                }
            }
            let silent_to = match &self.piece {
                None => Some(until),
                Some((begins, _)) if *begins > self.at => Some((*begins).min(until)),
                Some(_) => None,
            };
            if let Some(to) = silent_to {
                let silence = vec![0i16; (to - self.at) as usize * CHANNELS];
                writer.sound((self.at - self.first) as u64, &silence)?;
                self.at = to;
                continue;
            }
            let Some((begins, pcm)) = &self.piece else {
                continue;
            };
            let ends = begins + (pcm.len() / CHANNELS) as i64;
            if ends <= self.at {
                self.piece = None;
                continue;
            }
            let (from, to) = (
                (self.at - begins) as usize,
                (until.min(ends) - begins) as usize,
            );
            writer.sound(
                (self.at - self.first) as u64,
                &pcm[from * CHANNELS..to * CHANNELS],
            )?;
            self.at = begins + to as i64;
            if self.at >= ends {
                self.piece = None;
            }
        }
        Ok(())
    }
}

/// Pictures `first` to `last` of a kept recording, both among them, and the sound of exactly
/// that stretch, written to `into` as a recording of their own. `into` must not be there: it
/// appears only once it is whole. `tell` hears how many pictures are written, of how many.
pub fn write(
    media: &Media,
    from: &Path,
    index: &Index,
    first: usize,
    last: usize,
    into: &Path,
    tell: &dyn Fn(u32, u32),
) -> Result<Written, String> {
    write_with(media, from, index, first, last, into, STEPS, tell)
}

/// The same, its pictures drawn by the steps given: a recording's own, or coarser ones for a
/// copy that has to fit a size (the smaller copy, S5.14).
#[allow(clippy::too_many_arguments)]
pub fn write_with(
    media: &Media,
    from: &Path,
    index: &Index,
    first: usize,
    last: usize,
    into: &Path,
    steps: Steps,
    tell: &dyn Fn(u32, u32),
) -> Result<Written, String> {
    if first > last || last >= index.len() {
        return Err(format!(
            "pictures {first} to {last} of a recording that has {}",
            index.len()
        ));
    }
    if into.exists() {
        return Err(format!("{} is there already", into.display()));
    }
    let started = Instant::now();
    let (part, whole) = beside(into);
    let shape = Shape::of(index.width, index.height);
    let by = Encoder::of(shape);
    let mut made = cut(
        media, from, index, first, last, &part, &whole, steps, by, tell,
    );
    let _ = std::fs::remove_file(&part);
    // Where the card's encoder would not write it, Windows' own does: what leaves must not
    // depend on a card that is busy or refuses a size.
    if let (Err(why), Encoder::Card) = (&made, by) {
        crate::log(&format!(
            "a cut: the card's encoder did not write it ({why}); Windows' own is tried"
        ));
        let _ = std::fs::remove_file(&whole);
        made = cut(
            media,
            from,
            index,
            first,
            last,
            &part,
            &whole,
            steps,
            Encoder::Software,
            tell,
        );
        let _ = std::fs::remove_file(&part);
    }
    let (pictures, encoder) = match made {
        Ok(made) => made,
        Err(err) => {
            let _ = std::fs::remove_file(&whole);
            return Err(err);
        }
    };
    if let Err(err) = std::fs::rename(&whole, into) {
        let _ = std::fs::remove_file(&whole);
        return Err(format!("{} could not be named: {err}", into.display()));
    }
    let bytes = std::fs::metadata(into)
        .map_err(|err| format!("{}: {err}", into.display()))?
        .len();
    Ok(Written {
        pictures,
        seconds: (index.ends(last) - index.moment(first)) as f64 / SECOND as f64,
        bytes,
        encoder,
        took: started.elapsed(),
    })
}

/// The cut itself, into the working file and from it into the kept one. How many pictures
/// it holds and what compressed them.
#[allow(clippy::too_many_arguments)]
fn cut(
    media: &Media,
    from: &Path,
    index: &Index,
    first: usize,
    last: usize,
    part: &Path,
    whole: &Path,
    steps: Steps,
    by: Encoder,
    tell: &dyn Fn(u32, u32),
) -> Result<(u32, String), String> {
    let shape = Shape::of(index.width, index.height);
    if (shape.width, shape.height) != (index.width, index.height) {
        return Err(format!(
            "a recording of {}x{} is not of a size Recon writes",
            index.width, index.height
        ));
    }
    let reader = Reader::open(media, from)?;
    if reader.sound_shape()? != (RATE, CHANNELS as u32) {
        return Err("its sound is not the two sides at 48 kHz that Recon writes".to_string());
    }
    let (begins, ends) = (index.moment(first), index.ends(last));
    let total = (last - first + 1) as u32;
    let within = index.within();

    let card = Card::open(media)?;
    let writer = Writer::create(
        &card,
        part,
        shape,
        Container::Direct { fragment: None },
        steps,
        by,
    )?;
    // Windows' own encoder gives itself no name.
    let encoder = match by {
        Encoder::Software => "Windows' own H.264 encoder, in software".to_string(),
        Encoder::Card => writer
            .transforms()
            .into_iter()
            .find_map(|name| name.strip_suffix(" (the encoder)").map(str::to_string))
            .unwrap_or_else(|| "an encoder with no name".to_string()),
    };

    let fed = (|| -> Result<(), String> {
        reader.seek((begins - RUN_IN).max(0))?;
        let mut sound = Sound {
            reader: &reader,
            piece: None,
            ended: false,
            at: sample_at(begins),
            first: sample_at(begins),
        };
        let last_sample = sample_at(ends);
        let mut written = 0u32;
        while written < total {
            let Some(picture) = reader.picture()? else {
                return Err(format!(
                    "{} ended {} pictures short of the kept part's end",
                    from.display(),
                    total - written
                ));
            };
            let wanted = index.moment(first + written as usize);
            if picture.time + within < wanted {
                // On the way from the picture a player can start from to the first kept one.
                continue;
            }
            if picture.time - wanted > within {
                return Err(format!(
                    "picture {} begins at {wanted} and the reader went on to {} without it",
                    first + written as usize,
                    picture.time
                ));
            }
            // Each kept picture at its own tick, counted from the first: where the
            // recording has one at every tick, picture after picture from nothing.
            let Some(tick) = tick_at(wanted - begins, shape, within) else {
                return Err(format!(
                    "picture {} does not stand at one of the recording's {} ticks a second",
                    first + written as usize,
                    shape.rate
                ));
            };
            writer.picture_bytes(&picture.held.packed(), tick)?;
            written += 1;
            sound.feed(
                (sound.first + sample_at(shape.time(tick + 1))).min(last_sample),
                &writer,
            )?;
            tell(written, total);
        }
        sound.feed(last_sample, &writer)
    })();
    match fed {
        Ok(()) => writer.finish()?,
        Err(err) => {
            writer.abandon();
            return Err(err);
        }
    }
    drop(reader);

    let kept = Working::open(part)?.keep(part, whole)?;
    if kept.pictures != total as usize {
        return Err(format!(
            "the cut holds {} pictures, not the {total} between the handles",
            kept.pictures
        ));
    }
    Ok((total, encoder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_names_its_nearest_sample() {
        assert_eq!(sample_at(0), 0);
        assert_eq!(sample_at(SECOND), i64::from(RATE));
        // A thirtieth of a second, which Windows counts as 333,333: sample 1600 all the same.
        assert_eq!(sample_at(333_333), 1600);
        // A piece of 1024 samples begins where Windows rounds it to.
        assert_eq!(sample_at(213_333), 1024);
        assert_eq!(sample_at(2 * 213_333 + 1), 2048);
    }

    #[test]
    fn a_kept_picture_stands_at_its_own_tick() {
        let shape = Shape::of(1920, 1080);
        // Picture after picture, each a thirtieth on, as Windows counts them from picture 97.
        let from = 97 * SECOND / 30;
        for n in 0..400i64 {
            let offset = (97 + n) * SECOND / 30 - from;
            assert_eq!(tick_at(offset, shape, 334), Some(n as u32), "picture {n}");
        }
        // One that a crash left a gap before keeps the tick it had.
        assert_eq!(tick_at(5 * SECOND / 30 + 1, shape, 334), Some(5));
        // And one that stands between two ticks is no picture of a recording's.
        assert_eq!(tick_at(SECOND / 60, shape, 334), None);
    }

    #[test]
    fn a_cut_is_written_beside_its_name_until_it_is_whole() {
        let (part, whole) = beside(Path::new("out/Recon 2026-12-31 10.00.mp4"));
        assert_eq!(part, Path::new("out/Recon 2026-12-31 10.00.mp4.part"));
        assert_eq!(whole, Path::new("out/Recon 2026-12-31 10.00.mp4.tmp"));
    }
}
