//! Which picture of a recording is which, and one of them as a still (the plan's 3.8).
//!
//! The page plays a recording and says when the picture it shows begins; this says which
//! picture that is, from an index read out of the closed file's own bytes, and decodes exactly
//! that one. The index is never taken from the times handed to the writer: a file stores them
//! in a time base the writer chose. And the still never comes from the page: Windows decodes
//! it here, and Recon's own arithmetic turns it into colours (`colour.rs`), the same that told
//! the card how to write them.

use std::path::Path;

use super::boxes::{Kind, Walk};
use super::colour::{from_file, Nv12};
use super::media::Media;
use super::reader::Reader;

/// Whether a still's colour is weighed between the blocks a file keeps it in, as a player
/// weighs it, or is each block's own. Settled at S5.5 by holding both against the paused
/// player (`play_check.rs`).
pub const SMOOTH: bool = true;

/// When every picture of a kept file begins, and which of them a player can start from.
pub struct Index {
    /// In the ticks the file counts its pictures in.
    times: Vec<u64>,
    keys: Vec<bool>,
    /// How many bytes each picture takes in the file.
    bytes: Vec<u32>,
    ticks: u32,
    pub width: u32,
    pub height: u32,
    /// How long the pictures run, in seconds: to the end of the last one.
    pub length: f64,
}

impl Index {
    /// Of a kept file: one index, no edit list, and every picture shown in the order it is
    /// decoded in. A working file is refused: Windows hands its pictures back at other times
    /// than it holds them at (S5.4), and it is never played.
    pub fn of(file: &Path) -> Result<Index, String> {
        let walk = Walk::of(file)?;
        let named = |what: &str| format!("{}: {what}", file.display());
        if walk.fragments > 0 || walk.cut.is_some() {
            return Err(named("a working file has no index of its pictures yet"));
        }
        let track = walk
            .track(Kind::Pictures)
            .ok_or_else(|| named("no track of pictures"))?;
        let pictures = track
            .pictures
            .as_ref()
            .ok_or_else(|| named("its pictures are not described"))?;
        if track.edited || track.samples.iter().any(|sample| sample.shown_after != 0) {
            return Err(named(
                "its pictures are not shown in the order and at the times they are decoded",
            ));
        }
        if track.samples.is_empty()
            || track.ticks == 0
            || !track
                .samples
                .windows(2)
                .all(|pair| pair[0].time < pair[1].time)
        {
            return Err(named("its pictures do not follow one another in time"));
        }
        Ok(Index {
            times: track.samples.iter().map(|sample| sample.time).collect(),
            keys: track.samples.iter().map(|sample| sample.key).collect(),
            bytes: track.samples.iter().map(|sample| sample.length).collect(),
            ticks: track.ticks,
            width: u32::from(pictures.width),
            height: u32::from(pictures.height),
            length: track.seconds(track.end()),
        })
    }

    pub fn len(&self) -> usize {
        self.times.len()
    }

    /// When picture `n` begins, in seconds from the file's start.
    pub fn seconds(&self, n: usize) -> f64 {
        self.times[n] as f64 / f64::from(self.ticks)
    }

    /// The same in ten-millionths of a second, as Windows' reader counts.
    pub(super) fn moment(&self, n: usize) -> i64 {
        (u128::from(self.times[n]) * 10_000_000 / u128::from(self.ticks)) as i64
    }

    /// When picture `n` ends, in the same count: where the next begins, or the film's end.
    pub(super) fn ends(&self, n: usize) -> i64 {
        if n + 1 < self.times.len() {
            self.moment(n + 1)
        } else {
            (self.length * 1e7).round() as i64
        }
    }

    /// One tick of the file's own clock in that count: Windows hands a time back that much
    /// off at the most.
    pub(super) fn within(&self) -> i64 {
        10_000_000 / i64::from(self.ticks) + 1
    }

    /// How many bytes pictures `first` to `last` take in the file, both among them: what a
    /// copy of them weighs before its sound (the smaller copy, S5.14).
    pub fn weight(&self, first: usize, last: usize) -> u64 {
        self.bytes[first..=last.min(self.bytes.len() - 1)]
            .iter()
            .map(|&bytes| u64::from(bytes))
            .sum()
    }

    /// Whether picture `n` is one a player can start from.
    pub fn key(&self, n: usize) -> bool {
        self.keys[n]
    }

    /// The picture that begins nearest to a time a player gave for the picture it shows, in
    /// seconds, and how far from it that picture begins: nothing, when player and file agree.
    pub fn nearest(&self, seconds: f64) -> (usize, f64) {
        let ticks = seconds * f64::from(self.ticks);
        let after = self.times.partition_point(|&time| (time as f64) < ticks);
        let far = |n: usize| (self.times[n] as f64 - ticks).abs();
        let n = match after {
            0 => 0,
            n if n == self.times.len() => n - 1,
            n if far(n - 1) <= far(n) => n - 1,
            n => n,
        };
        (n, (self.times[n] as f64 - ticks) / f64::from(self.ticks))
    }

    /// The picture on screen at a moment of the film, in seconds: the last that has begun.
    pub fn showing(&self, seconds: f64) -> usize {
        let ticks = seconds * f64::from(self.ticks);
        self.times
            .partition_point(|&time| time as f64 <= ticks)
            .saturating_sub(1)
    }

    /// The pictures a trim keeps, first and last, both among them: its start at the picture
    /// that begins nearest, its end at the picture's end that lies nearest, and one picture
    /// at the least (the plan's 3.9; S5.13).
    pub fn kept(&self, from: f64, to: f64) -> (usize, usize) {
        let first = self.nearest(from).0;
        let count = self.times.len();
        // Where a picture ends the next begins, and the last ends with the film.
        let last_begins = self.seconds(count - 1);
        let after = if to >= (last_begins + self.length) / 2.0 {
            count
        } else {
            self.nearest(to).0
        };
        (first, after.saturating_sub(1).max(first))
    }

    /// From when to when those pictures run, in seconds: the first's beginning and the
    /// last's end.
    pub fn span(&self, first: usize, last: usize) -> (f64, f64) {
        (
            self.seconds(first),
            if last + 1 < self.times.len() {
                self.seconds(last + 1)
            } else {
                self.length
            },
        )
    }

    /// Every picture a player can start from.
    pub fn keys(&self) -> Vec<usize> {
        (0..self.keys.len()).filter(|&n| self.keys[n]).collect()
    }

    /// The last picture a player can start from, at picture `n` or before it.
    pub fn key_before(&self, n: usize) -> usize {
        (0..=n).rev().find(|&at| self.keys[at]).unwrap_or(0)
    }
}

/// Picture `n` as the file holds it, and how many pictures were decoded on the way to it: the
/// reader starts from a picture a player can start from and reads on to the exact one.
pub fn held(media: &Media, file: &Path, index: &Index, n: usize) -> Result<(Nv12, usize), String> {
    if n >= index.len() {
        return Err(format!(
            "picture {n} of {}, which has {}",
            file.display(),
            index.len()
        ));
    }
    let wanted = index.moment(n);
    let within = index.within();
    let reader = Reader::open(media, file)?;
    reader.seek(wanted)?;
    let mut decoded = 0;
    while let Some(picture) = reader.picture()? {
        decoded += 1;
        if picture.time + within < wanted {
            continue;
        }
        if picture.time - wanted > within {
            return Err(format!(
                "picture {n} begins at {wanted} and the reader went on to {} without it",
                picture.time
            ));
        }
        return Ok((picture.held, decoded));
    }
    Err(format!(
        "{} ended before picture {n}, {decoded} pictures on",
        file.display()
    ))
}

/// One picture of a recording, at its own size and in its own colours.
pub struct Still {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue and a solid alpha, top row first.
    pub rgba: Vec<u8>,
}

/// Picture `n` as a still: "annotate this frame".
pub fn still(media: &Media, file: &Path, index: &Index, n: usize) -> Result<Still, String> {
    let (held, _) = held(media, file, index, n)?;
    Ok(Still {
        width: held.width,
        height: held.height,
        rgba: held.rgba(from_file, SMOOTH),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures at thirty a second in a file that counts thirty thousand ticks, a key frame
    /// every five of them.
    fn index(pictures: u64) -> Index {
        Index {
            times: (0..pictures).map(|n| n * 1000).collect(),
            keys: (0..pictures).map(|n| n % 5 == 0).collect(),
            // A picture a player can start from is the heavy one.
            bytes: (0..pictures)
                .map(|n| if n % 5 == 0 { 9_000 } else { 400 })
                .collect(),
            ticks: 30_000,
            width: 64,
            height: 64,
            length: pictures as f64 / 30.0,
        }
    }

    #[test]
    fn a_player_s_time_names_the_picture_that_begins_there() {
        let index = index(90);
        for n in [0usize, 1, 29, 30, 89] {
            let (found, off) = index.nearest(index.seconds(n));
            assert_eq!((found, off.abs() < 1e-9), (n, true), "picture {n}");
            // A player rounds a time to a millionth of a second: still that picture, and how
            // far off is said.
            let rounded = (index.seconds(n) * 1e6).floor() / 1e6;
            let (found, off) = index.nearest(rounded);
            assert_eq!(found, n);
            assert!((0.0..1.1e-6).contains(&off), "picture {n} is {off} s off");
        }
        // Before the first and past the last, the nearest is the end.
        assert_eq!(index.nearest(-1.0).0, 0);
        assert_eq!(index.nearest(99.0).0, 89);
        // Halfway between two the earlier one, and how far it is.
        let (found, off) = index.nearest(0.05);
        assert_eq!(found, 1);
        assert!((off + 1.0 / 60.0).abs() < 1e-9);
    }

    #[test]
    fn the_picture_on_screen_is_the_last_that_has_begun() {
        let index = index(90);
        assert_eq!(index.showing(0.0), 0);
        assert_eq!(index.showing(0.0333), 0);
        assert_eq!(index.showing(1.0 / 30.0), 1);
        assert_eq!(index.showing(1.0 / 30.0 + 0.001), 1);
        assert_eq!(index.showing(2.999), 89);
        assert_eq!(index.showing(50.0), 89);
        assert_eq!(index.showing(-3.0), 0);
    }

    #[test]
    fn a_trim_stands_at_pictures_own_edges() {
        let index = index(90);
        // The whole of it.
        assert_eq!(index.kept(0.0, 3.0), (0, 89));
        assert_eq!(index.kept(-1.0, 99.0), (0, 89));
        assert_eq!(index.span(0, 89), (0.0, 3.0));
        // Handles that stand between pictures go to the nearest edge each.
        assert_eq!(index.kept(1.01, 2.01), (30, 59));
        assert_eq!(index.kept(1.02, 1.98), (31, 58));
        let (from, to) = index.span(30, 59);
        assert!((from - 1.0).abs() < 1e-9 && (to - 2.0).abs() < 1e-9);
        // What was kept reads back as the same pictures, whatever a file rounds it to.
        assert_eq!(index.kept(from, to), (30, 59));
        assert_eq!(index.kept(from + 1e-7, to - 1e-7), (30, 59));
        // The last picture alone, and handles that have crossed: one picture at the least.
        assert_eq!(index.kept(2.99, 3.0), (89, 89));
        assert_eq!(index.kept(2.0, 1.0), (60, 60));
        assert_eq!(index.kept(0.0, 0.0), (0, 0));
        assert_eq!(index.span(89, 89).1, 3.0);
    }

    #[test]
    fn a_picture_is_reached_from_the_last_one_a_player_can_start_from() {
        let index = index(90);
        // What a stretch weighs is its pictures' own bytes, both ends among them.
        assert_eq!(index.weight(0, 0), 9_000);
        assert_eq!(index.weight(1, 4), 1_600);
        assert_eq!(index.weight(0, 89), 18 * 9_000 + 72 * 400);
        assert_eq!(index.key_before(0), 0);
        assert_eq!(index.key_before(4), 0);
        assert_eq!(index.key_before(5), 5);
        assert_eq!(index.key_before(89), 85);
        // In Windows' own count, a thirtieth of a second is 333,333 and never 333,334.
        assert_eq!(index.moment(1), 333_333);
        assert_eq!(index.moment(30), 10_000_000);
    }
}
