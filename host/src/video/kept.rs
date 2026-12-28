//! The kept file (the plan's 3.6). A recording is written in fragments, so that a crash leaves
//! all but its last moments on disk; this writes it again as an ordinary MP4, with one index at
//! its front and every picture and every piece of sound byte for byte as the encoder made them.
//!
//! Recon's own, from the file format's specification (ISO/IEC 14496-12), and it asks Windows
//! nothing. Windows' reader hands a fragment's times back a tick early (S5.1), and a kept file
//! made through it would no longer run at an even thirty a second.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::boxes::{Kind, Sample, Track, Walk};

/// The movie's own clock when there is no sound to lend it one.
const TICKS: u32 = 48_000;

/// How much of a file is copied in one piece.
const PIECE: usize = 4 << 20;

/// How many last samples that end in a zero are let go, one after the other, before the rest
/// is taken as it is: a whole sample can end in one too.
const TORN: usize = 8;

/// A file read here and there, mostly onwards: what was read ahead is kept while the next
/// place lies in it, where a plain seek would throw it away each time.
pub(super) struct Skim {
    file: BufReader<File>,
    /// Where the next byte would be read from, while that is known.
    at: Option<u64>,
}

impl Skim {
    pub(super) fn open(file: &Path) -> Result<Skim, String> {
        let opened = File::open(file).map_err(|err| format!("{}: {err}", file.display()))?;
        Ok(Skim {
            file: BufReader::with_capacity(PIECE, opened),
            at: Some(0),
        })
    }

    /// Fills `into` with the bytes from `at` on.
    pub(super) fn read(&mut self, at: u64, into: &mut [u8]) -> std::io::Result<()> {
        // A read that fails leaves the file nobody knows where, so the place is forgotten
        // until one succeeds, and the read after a failed one counts from the file's start.
        match self.at.take() {
            Some(now) => self.file.seek_relative(at as i64 - now as i64)?,
            None => self.file.seek(SeekFrom::Start(at)).map(drop)?,
        }
        self.file.read_exact(into)?;
        self.at = Some(at + into.len() as u64);
        Ok(())
    }
}

/// A working file, as far as it can be trusted.
pub struct Working {
    tracks: Vec<Track>,
    made: u64,
    /// Whether the writer closed the file itself: only then does it end in the writer's own
    /// last box. That box says the file was closed, not that Windows put all of it on the
    /// disk, so a file found at a later start is proved all the same.
    pub closed: bool,
    /// Where the file stopped making sense before its end, and why.
    pub stopped: Option<String>,
}

/// What was kept.
#[derive(Debug, PartialEq)]
pub struct Kept {
    pub pictures: usize,
    pub sound: usize,
    pub bytes: u64,
    /// How many samples had to last longer than they said, to close a gap in time behind them.
    pub stretched: usize,
}

impl Working {
    /// Reads the file's own indexes, and lets go of every sample whose bytes are not all there:
    /// a fragment the writer had begun when the program ended.
    pub fn open(file: &Path) -> Result<Working, String> {
        let walk = Walk::of(file)?;
        let closed = walk.cut.is_none()
            && walk
                .boxes
                .last()
                .is_some_and(|last| last.depth == 0 && last.kind == "mfra");
        let mut tracks: Vec<Track> = walk
            .tracks
            .into_iter()
            .filter(|track| track.kind != Kind::Other)
            .collect();
        if !tracks.iter().any(|track| track.kind == Kind::Pictures) {
            return Err(format!(
                "{} does not say what its pictures are",
                file.display()
            ));
        }
        for track in &mut tracks {
            let whole = track
                .samples
                .iter()
                .take_while(|s| s.at.saturating_add(u64::from(s.length)) <= walk.read_until)
                .count();
            track.samples.truncate(whole);
        }
        Ok(Working {
            tracks,
            made: walk.made,
            closed,
            stopped: walk.cut,
        })
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// How long the pictures run, in seconds.
    pub fn seconds(&self) -> f64 {
        self.tracks
            .iter()
            .find(|track| track.kind == Kind::Pictures)
            .map_or(0.0, |track| track.seconds(track.end()))
    }

    /// Reads every sample and keeps the file up to the first one that cannot be what it says
    /// it is. After a power cut Windows hands back zeros for what never reached the disk, and
    /// the boxes around such a stretch can be whole: the fragment's index was written, its
    /// pictures were not. For every file this run of Recon did not close itself: one found at
    /// a start, whether the writer closed it or not, since a power cut just after Stop leaves
    /// a closed file with a hole in it as easily as an open one.
    ///
    /// A picture is pieces, each with its length before it, that fill it exactly, and no piece
    /// of H.264 holds three zero bytes in a row: the format forbids it. It is a place to start
    /// from exactly when it says so itself. A piece of sound is never all zeros. Each sample
    /// begins where the one before it ended: a pause is taken out of a recording's clocks, so
    /// a whole file has no gap (the plan's 3.4). A sample whose last bytes alone were lost
    /// passes all of these, so the last sample left is let go as well while it ends in a
    /// zero. What this cannot see is a gap inside one piece of sound, with whole samples
    /// after it.
    pub fn proved(mut self, file: &Path) -> Result<Working, String> {
        let mut bytes = Skim::open(file)?;
        let mut held = Vec::new();
        let mut bad: Option<(u64, String)> = None;
        // Zeros can lie over the figures of a fragment's index and leave its boxes whole: then
        // a sample lasts no time at all, or does not begin where the one before it ended.
        for track in &self.tracks {
            let mut ends = 0;
            for sample in &track.samples {
                if sample.lasts == 0 || sample.time != ends {
                    if bad.as_ref().is_none_or(|(at, _)| sample.at < *at) {
                        bad = Some((sample.at, "a sample out of its time".to_string()));
                    }
                    break;
                }
                ends = sample.time + u64::from(sample.lasts);
            }
        }
        for (track, _, sample) in in_file_order(&self.tracks) {
            if bad.as_ref().is_some_and(|(at, _)| sample.at >= *at) {
                break;
            }
            let prefix = self.tracks[track]
                .pictures
                .as_ref()
                .map(|pictures| pictures.length_bytes);
            held.resize(sample.length as usize, 0);
            let read = bytes.read(sample.at, &mut held);
            let wrong = match (read, prefix) {
                (Err(err), _) => Some(format!("cannot be read: {err}")),
                (Ok(()), Some(prefix)) => picture_is_wrong(&held, prefix, sample.key),
                (Ok(()), None) => held
                    .iter()
                    .all(|&byte| byte == 0)
                    .then(|| "a piece of sound that is all zeros".to_string()),
            };
            if let Some(why) = wrong {
                bad = Some((sample.at, why));
                break;
            }
        }
        if let Some((at, why)) = bad {
            for track in &mut self.tracks {
                let whole = track.samples.iter().take_while(|s| s.at < at).count();
                track.samples.truncate(whole);
            }
            self.stopped = Some(format!("{why}, at byte {at}"));
        }
        for _ in 0..TORN {
            let last = self
                .tracks
                .iter()
                .enumerate()
                .filter_map(|(n, track)| Some((track.samples.last()?, n)))
                .max_by_key(|(sample, _)| sample.at);
            let Some((sample, track)) = last else {
                break;
            };
            let mut end = [1];
            let read = bytes.read(sample.at + u64::from(sample.length) - 1, &mut end);
            if read.is_ok() && end[0] != 0 {
                break;
            }
            self.stopped
                .get_or_insert_with(|| "a last sample that ends in a zero".to_string());
            self.tracks[track].samples.pop();
        }
        Ok(self)
    }

    /// The file with its end taken off: every sample that ends after `at`, in ten-millionths
    /// of a second, is let go. For a recording that a lock ended: the notice of a lock comes
    /// after the lock, so the last moments are not trusted (the plan's 3.2). A sample that
    /// ends exactly there stays: `at` is itself a picture's end rounded down to a
    /// ten-millionth, so one more is allowed.
    pub fn cut(mut self, at: i64) -> Working {
        let at = at.max(0) as u128 + 1;
        for track in &mut self.tracks {
            let ticks = u128::from(track.ticks.max(1));
            let whole = track
                .samples
                .iter()
                .take_while(|sample| {
                    (u128::from(sample.time) + u128::from(sample.lasts)) * 10_000_000 <= at * ticks
                })
                .count();
            track.samples.truncate(whole);
        }
        self
    }

    /// How many pictures it holds.
    pub fn pictures(&self) -> usize {
        self.tracks
            .iter()
            .find(|track| track.kind == Kind::Pictures)
            .map_or(0, |track| track.samples.len())
    }

    /// Writes the kept file, and has Windows put it on the disk before this returns. It is
    /// for the caller to give it its lasting name, and only after that to let the working file
    /// go: a file half written under the lasting name would look whole.
    pub fn keep(&self, from: &Path, into: &Path) -> Result<Kept, String> {
        for track in &self.tracks {
            if track.samples.first().is_some_and(|first| first.time != 0) {
                return Err("a track that does not start at zero is not kept yet".to_string());
            }
            if track.samples.iter().any(|sample| sample.shown_after != 0) {
                return Err("pictures shown out of their order are not kept yet".to_string());
            }
        }
        // Where each sample goes: one after the other, in the order the working file has them,
        // so pictures and sound stay as close to each other as the encoder wrote them. A chunk
        // is a run of one track's samples.
        let mut chunks: Vec<Vec<(u64, u32)>> = vec![Vec::new(); self.tracks.len()];
        let mut spans: Vec<(u64, u64)> = Vec::new();
        let (mut at, mut before) = (0u64, usize::MAX);
        for (track, _, sample) in in_file_order(&self.tracks) {
            match chunks[track].last_mut() {
                Some(chunk) if before == track => chunk.1 += 1,
                _ => chunks[track].push((at, 1)),
            }
            before = track;
            match spans.last_mut() {
                Some(span) if span.0 + span.1 == sample.at && span.1 < PIECE as u64 => {
                    span.1 += u64::from(sample.length)
                }
                _ => spans.push((sample.at, u64::from(sample.length))),
            }
            at += u64::from(sample.length);
        }
        let payload = at;

        let kind = boxed(b"ftyp", &[b"mp42", &[0; 4][..], b"mp41", b"isom"].concat());
        // The index is as long whatever the places in it are, but for how wide a place is.
        let wide = payload + self.index(&chunks, 0, true).1.len() as u64 + 64 > u64::from(u32::MAX);
        let long_data = payload + 8 > u64::from(u32::MAX);
        let base = kind.len() as u64
            + self.index(&chunks, 0, wide).1.len() as u64
            + if long_data { 16 } else { 8 };
        let (stretched, index) = self.index(&chunks, base, wide);

        let problem = |err: std::io::Error| format!("{}: {err}", into.display());
        let made = File::create(into).map_err(problem)?;
        let mut out = BufWriter::with_capacity(PIECE, made);
        out.write_all(&kind).map_err(problem)?;
        out.write_all(&index).map_err(problem)?;
        if long_data {
            out.write_all(&[0, 0, 0, 1]).map_err(problem)?;
            out.write_all(b"mdat").map_err(problem)?;
            out.write_all(&(payload + 16).to_be_bytes())
                .map_err(problem)?;
        } else {
            out.write_all(&(payload as u32 + 8).to_be_bytes())
                .map_err(problem)?;
            out.write_all(b"mdat").map_err(problem)?;
        }
        let mut source = File::open(from).map_err(|err| format!("{}: {err}", from.display()))?;
        let mut piece = vec![0; PIECE];
        for (at, length) in spans {
            source
                .seek(SeekFrom::Start(at))
                .map_err(|err| format!("{}: {err}", from.display()))?;
            let mut left = length as usize;
            while left > 0 {
                let now = left.min(PIECE);
                source
                    .read_exact(&mut piece[..now])
                    .map_err(|err| format!("{}: {err}", from.display()))?;
                out.write_all(&piece[..now]).map_err(problem)?;
                left -= now;
            }
        }
        // On the disk before it is given its name (`project-os/Code_review.md`).
        let made = out.into_inner().map_err(|err| problem(err.into_error()))?;
        made.sync_all().map_err(problem)?;
        let count = |kind| {
            self.tracks
                .iter()
                .filter(|track| track.kind == kind)
                .map(|track| track.samples.len())
                .sum()
        };
        Ok(Kept {
            pictures: count(Kind::Pictures),
            sound: count(Kind::Sound),
            bytes: base + payload,
            stretched,
        })
    }

    /// The one index of the kept file, `moov`, for a file whose samples begin at `base`, and
    /// how many samples it had to stretch.
    fn index(&self, chunks: &[Vec<(u64, u32)>], base: u64, wide: bool) -> (usize, Vec<u8>) {
        let ticks = self
            .tracks
            .iter()
            .find(|track| track.kind == Kind::Sound)
            .map_or(TICKS, |track| track.ticks);
        let in_movie = |track: &Track| {
            (u128::from(track.end()) * u128::from(ticks)).div_ceil(u128::from(track.ticks.max(1)))
                as u64
        };
        let longest = self.tracks.iter().map(in_movie).max().unwrap_or(0);
        // The narrow form of a date ends in 2040, and of a length after some hours; one that
        // does not fit makes all of them wide, so no box has to be asked which it is.
        let long = [self.made, longest]
            .into_iter()
            .chain(self.tracks.iter().map(Track::end))
            .any(|number| number > u64::from(u32::MAX));
        const UNTURNED: [u32; 9] = [0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000];
        let unturned: Vec<u8> = UNTURNED.iter().flat_map(|n| n.to_be_bytes()).collect();

        let mut movie = Vec::new();
        let mut head = when(long, self.made, ticks, longest);
        // At its own speed and its own loudness.
        head.extend(0x1_0000u32.to_be_bytes());
        head.extend(0x100u16.to_be_bytes());
        head.extend([0; 10]);
        head.extend(&unturned);
        head.extend([0; 24]);
        head.extend((self.tracks.len() as u32 + 1).to_be_bytes());
        movie.extend(full(b"mvhd", u8::from(long), 0, &head));

        let mut stretched = 0;
        for (n, track) in self.tracks.iter().enumerate() {
            let pictures = track.pictures.as_ref();
            let lasts = in_movie(track);
            let mut head = Vec::new();
            let stamp = |into: &mut Vec<u8>, number: u64| {
                if long {
                    into.extend(number.to_be_bytes())
                } else {
                    into.extend((number as u32).to_be_bytes())
                }
            };
            stamp(&mut head, self.made);
            stamp(&mut head, self.made);
            head.extend((n as u32 + 1).to_be_bytes());
            head.extend([0; 4]);
            stamp(&mut head, lasts);
            head.extend([0; 8]);
            // The layer, the group, and how loud: sound is, pictures are not.
            head.extend([0; 4]);
            head.extend(if pictures.is_some() { 0u16 } else { 0x100 }.to_be_bytes());
            head.extend([0; 2]);
            head.extend(&unturned);
            let (width, height) = pictures.map_or((0, 0), |p| (p.width, p.height));
            head.extend((u32::from(width) << 16).to_be_bytes());
            head.extend((u32::from(height) << 16).to_be_bytes());
            // Switched on, and part of the film.
            let about = full(b"tkhd", u8::from(long), 3, &head);

            let mut media = Vec::new();
            let mut head = when(long, self.made, track.ticks, track.end());
            // The language is not said, and nothing after it.
            head.extend(0x55c4u16.to_be_bytes());
            head.extend([0; 2]);
            media.extend(full(b"mdhd", u8::from(long), 0, &head));
            let mut handler = vec![0; 4];
            handler.extend(if pictures.is_some() { b"vide" } else { b"soun" });
            handler.extend([0; 12]);
            handler.extend(if pictures.is_some() {
                &b"VideoHandler\0"[..]
            } else {
                &b"SoundHandler\0"[..]
            });
            media.extend(full(b"hdlr", 0, 0, &handler));

            let mut inside = if pictures.is_some() {
                full(b"vmhd", 0, 1, &[0; 8])
            } else {
                full(b"smhd", 0, 0, &[0; 4])
            };
            // The samples are in this very file.
            let here = full(b"url ", 0, 1, &[]);
            let list = full(b"dref", 0, 0, &[&1u32.to_be_bytes()[..], &here].concat());
            inside.extend(boxed(b"dinf", &list));
            let (more, table) = table(track, &chunks[n], base, wide);
            stretched += more;
            inside.extend(table);
            media.extend(boxed(b"minf", &inside));
            movie.extend(boxed(b"trak", &[about, boxed(b"mdia", &media)].concat()));
        }
        (stretched, boxed(b"moov", &movie))
    }
}

/// Every sample of every track in the order the file holds them: which track, which of its
/// samples, and the sample.
fn in_file_order(tracks: &[Track]) -> Vec<(usize, usize, Sample)> {
    let mut all: Vec<(usize, usize, Sample)> = tracks
        .iter()
        .enumerate()
        .flat_map(|(track, its)| {
            its.samples
                .iter()
                .enumerate()
                .map(move |(n, sample)| (track, n, *sample))
        })
        .collect();
    all.sort_by_key(|(track, n, sample)| (sample.at, *track, *n));
    all
}

/// Why a picture's bytes cannot be the picture its index says, or `None`. `key` is whether the
/// index has it as a place to start from: such a picture holds a piece of kind 5, and no
/// other does.
fn picture_is_wrong(bytes: &[u8], prefix: usize, key: bool) -> Option<String> {
    let mut rest = bytes;
    let mut starts = false;
    if rest.is_empty() {
        return Some("a picture of no bytes".to_string());
    }
    while !rest.is_empty() {
        if rest.len() < prefix {
            return Some("a picture that ends inside a length".to_string());
        }
        let length = rest[..prefix]
            .iter()
            .fold(0usize, |sum, &byte| sum << 8 | usize::from(byte));
        let Some(piece) = rest[prefix..].get(..length).filter(|_| length > 0) else {
            return Some("a picture whose pieces do not fill it".to_string());
        };
        if piece[0] & 0x80 != 0 {
            return Some("a piece of a picture that begins as none can".to_string());
        }
        if piece.windows(3).any(|three| three == [0, 0, 0]) {
            return Some("three zero bytes in a row inside a picture".to_string());
        }
        starts |= piece[0] & 31 == 5;
        rest = &rest[prefix + length..];
    }
    (starts != key).then(|| "a picture that is not the kind its index says".to_string())
}

/// The table of one track's samples, `stbl`: how long each lasts, which a player can start
/// from, how they lie in chunks, how many bytes each has, and where each chunk begins.
fn table(track: &Track, chunks: &[(u64, u32)], base: u64, wide: bool) -> (usize, Vec<u8>) {
    let samples = &track.samples;
    let mut table = track.description.clone();

    // A sample lasts until the next begins. Where the working file left a gap in time, the
    // sample before it is the one that lasts longer, as a still picture would.
    let mut stretched = 0;
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for (n, sample) in samples.iter().enumerate() {
        let lasts = match samples.get(n + 1) {
            Some(next) => next.time.saturating_sub(sample.time) as u32,
            None => sample.lasts,
        };
        stretched += usize::from(lasts != sample.lasts);
        match runs.last_mut() {
            Some(run) if run.1 == lasts => run.0 += 1,
            _ => runs.push((1, lasts)),
        }
    }
    table.extend(listed(
        b"stts",
        runs.iter().flat_map(|&(count, lasts)| [count, lasts]),
    ));

    if samples.iter().any(|sample| !sample.key) {
        let keys = samples
            .iter()
            .enumerate()
            .filter(|(_, sample)| sample.key)
            .map(|(n, _)| n as u32 + 1);
        table.extend(listed(b"stss", keys));
    }

    // Runs of chunks that hold as many samples each.
    let mut alike: Vec<(u32, u32)> = Vec::new();
    for (n, &(_, count)) in chunks.iter().enumerate() {
        if alike.last().is_none_or(|run| run.1 != count) {
            alike.push((n as u32 + 1, count));
        }
    }
    let mut body = (alike.len() as u32).to_be_bytes().to_vec();
    for (first, count) in alike {
        body.extend([first, count, 1].iter().flat_map(|n| n.to_be_bytes()));
    }
    table.extend(full(b"stsc", 0, 0, &body));

    let mut body = vec![0; 4];
    body.extend((samples.len() as u32).to_be_bytes());
    body.extend(
        samples
            .iter()
            .flat_map(|sample| sample.length.to_be_bytes()),
    );
    table.extend(full(b"stsz", 0, 0, &body));

    let mut body = (chunks.len() as u32).to_be_bytes().to_vec();
    for &(at, _) in chunks {
        if wide {
            body.extend((base + at).to_be_bytes());
        } else {
            body.extend(((base + at) as u32).to_be_bytes());
        }
    }
    table.extend(full(if wide { b"co64" } else { b"stco" }, 0, 0, &body));
    (stretched, boxed(b"stbl", &table))
}

/// A box: its length, its kind, and what is in it.
fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut made = (body.len() as u32 + 8).to_be_bytes().to_vec();
    made.extend(kind);
    made.extend(body);
    made
}

/// A box that says its version and its flags first.
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let first = u32::from(version) << 24 | flags;
    boxed(kind, &[&first.to_be_bytes()[..], body].concat())
}

/// When a thing was made and changed, its ticks a second, and how long it runs: what `mvhd`
/// and `mdhd` begin with, in the wide form or the narrow.
fn when(long: bool, made: u64, ticks: u32, lasts: u64) -> Vec<u8> {
    let mut head = Vec::new();
    if long {
        head.extend(made.to_be_bytes());
        head.extend(made.to_be_bytes());
        head.extend(ticks.to_be_bytes());
        head.extend(lasts.to_be_bytes());
    } else {
        head.extend((made as u32).to_be_bytes());
        head.extend((made as u32).to_be_bytes());
        head.extend(ticks.to_be_bytes());
        head.extend((lasts as u32).to_be_bytes());
    }
    head
}

/// A box that is a count and then that many numbers.
fn listed(kind: &[u8; 4], numbers: impl Iterator<Item = u32>) -> Vec<u8> {
    let numbers: Vec<u32> = numbers.collect();
    // `stts` counts pairs, the others single numbers.
    let count = if kind == b"stts" {
        numbers.len() / 2
    } else {
        numbers.len()
    } as u32;
    let mut body = count.to_be_bytes().to_vec();
    body.extend(numbers.iter().flat_map(|n| n.to_be_bytes()));
    full(kind, 0, 0, &body)
}

#[cfg(test)]
mod tests {
    use super::super::boxes::tests::fragmented;
    use super::*;

    /// A folder of the test's own, under the test executable's, inside the project.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::current_exe()
            .expect("the test executable")
            .with_file_name(format!("kept-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        dir
    }

    /// Every sample of a file's first track: its figures and its bytes.
    fn samples(file: &Path) -> Vec<(u64, u32, bool, Vec<u8>)> {
        let walk = Walk::of(file).expect("read");
        let bytes = std::fs::read(file).expect("read");
        walk.tracks[0]
            .samples
            .iter()
            .map(|s| {
                let held = bytes[s.at as usize..][..s.length as usize].to_vec();
                (s.time, s.lasts, s.key, held)
            })
            .collect()
    }

    /// A read that fails, here one that runs past the file's end, leaves the next read its
    /// own place: the proving goes on reading after a sample it could not read.
    #[test]
    fn a_read_after_one_that_failed_is_from_its_own_place() {
        let dir = scratch("skim");
        let file = dir.join("bytes");
        std::fs::write(&file, [10, 11, 12, 13, 14, 15, 16, 17]).expect("written");
        let mut bytes = Skim::open(&file).expect("opened");
        let mut four = [0; 4];
        bytes.read(2, &mut four).expect("read");
        assert_eq!(four, [12, 13, 14, 15]);
        assert!(bytes.read(5, &mut [0; 10]).is_err());
        bytes.read(0, &mut four).expect("read");
        assert_eq!(four, [10, 11, 12, 13]);
        bytes.read(4, &mut four).expect("read");
        assert_eq!(four, [14, 15, 16, 17]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_working_file_is_kept_sample_for_sample_with_one_index_at_the_front() {
        let dir = scratch("whole");
        let (working, kept) = (dir.join("recording.part.mp4"), dir.join("recording.mp4"));
        std::fs::write(&working, fragmented()).expect("written");
        let found = Working::open(&working).expect("opened");
        assert!(!found.closed && found.stopped.is_none());
        let written = found
            .proved(&working)
            .expect("proved")
            .keep(&working, &kept)
            .expect("kept");
        assert_eq!(
            (written.pictures, written.sound, written.stretched),
            (3, 0, 0)
        );
        assert_eq!(
            written.bytes,
            std::fs::metadata(&kept).expect("there").len()
        );
        let walk = Walk::of(&kept).expect("read");
        assert_eq!((walk.cut.clone(), walk.fragments), (None, 0));
        let kinds: Vec<&str> = walk
            .boxes
            .iter()
            .filter(|b| b.depth == 0)
            .map(|b| b.kind.as_str())
            .collect();
        assert_eq!(kinds, ["ftyp", "moov", "mdat"]);
        assert_eq!(samples(&kept), samples(&working));
        assert_eq!(samples(&kept).len(), 3);
        // Done again, it is the same file to the last byte.
        let again = dir.join("again.mp4");
        Working::open(&working)
            .expect("opened")
            .keep(&working, &again)
            .expect("kept");
        assert_eq!(
            std::fs::read(&again).expect("read"),
            std::fs::read(&kept).expect("read")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A recording that a lock ended loses its end: every picture that ends after the cut,
    /// and none that ends exactly on it.
    #[test]
    fn a_file_cut_back_keeps_the_pictures_that_end_by_then_and_no_other() {
        let dir = scratch("cut");
        let (working, kept) = (dir.join("recording.part.mp4"), dir.join("recording.mp4"));
        std::fs::write(&working, fragmented()).expect("written");
        let all = samples(&working);
        let ticks = Walk::of(&working).expect("read").tracks[0].ticks;
        // In ten-millionths of a second, rounded down as the recorder's own figure is.
        let ends =
            |n: usize| ((all[n].0 + u64::from(all[n].1)) * 10_000_000 / u64::from(ticks)) as i64;
        for (at, left) in [
            (i64::MAX / 2, 3),
            (ends(2), 3),
            (ends(2) - 2, 2),
            (ends(1), 2),
            (ends(0), 1),
            (ends(0) - 2, 0),
            (-5, 0),
        ] {
            let cut = Working::open(&working).expect("opened").cut(at);
            assert_eq!(cut.pictures(), left, "cut at {at}");
            if left > 0 {
                cut.keep(&working, &kept).expect("kept");
                assert_eq!(samples(&kept), all[..left], "cut at {at}");
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Cut anywhere, or zeros from anywhere on, or a hole of zeros anywhere, as long as the
    /// smallest piece of a disk: what is kept is a beginning of the file's own samples, each
    /// with its own figures and bytes, and none that a lost byte touched.
    #[test]
    fn a_working_file_torn_anywhere_keeps_only_samples_no_lost_byte_touched() {
        let dir = scratch("torn");
        let (working, kept) = (dir.join("recording.part.mp4"), dir.join("recording.mp4"));
        let whole = fragmented();
        std::fs::write(&working, &whole).expect("written");
        let all = samples(&working);
        let places: Vec<(u64, u32)> = Walk::of(&working).expect("read").tracks[0]
            .samples
            .iter()
            .map(|s| (s.at, s.length))
            .collect();
        let first_index = whole
            .windows(4)
            .position(|four| four == b"moof")
            .expect("a fragment")
            - 4;
        let mut tried = 0;
        for from in first_index..whole.len() {
            let cut = whole[..from].to_vec();
            let mut zeros = whole.clone();
            zeros[from..].fill(0);
            let mut hole = whole.clone();
            let to = (from + 64).min(whole.len());
            hole[from..to].fill(0);
            for (what, torn, lost) in [
                ("cut", cut, from..whole.len()),
                ("zeros", zeros, from..whole.len()),
                ("a hole", hole, from..to),
            ] {
                std::fs::write(&working, &torn).expect("written");
                let found = Working::open(&working)
                    .and_then(|found| found.proved(&working))
                    .unwrap_or_else(|err| panic!("{what} from {from}: {err}"));
                let written = found.keep(&working, &kept).expect("kept");
                let have = samples(&kept);
                assert_eq!(have.len(), written.pictures);
                assert!(have.len() <= all.len(), "{what} from {from}");
                for (n, sample) in have.iter().enumerate() {
                    // Zeros where the file had zeros already lose nothing.
                    let touched = lost.clone().any(|at| {
                        (places[n].0..places[n].0 + u64::from(places[n].1)).contains(&(at as u64))
                            && whole[at] != 0
                    });
                    assert!(
                        !touched,
                        "{what} from {from}: sample {n} was kept though torn"
                    );
                    assert_eq!(sample, &all[n], "{what} from {from}: sample {n}");
                }
                tried += 1;
            }
        }
        assert!(tried > 300, "{tried} ways of tearing it");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_picture_is_pieces_that_fill_it_and_hold_no_three_zeros() {
        let piece = |body: &[u8]| [&(body.len() as u32).to_be_bytes()[..], body].concat();
        let good = [piece(&[0x65, 1, 0, 0, 3, 0, 9]), piece(&[0x41, 7])].concat();
        assert_eq!(picture_is_wrong(&good, 4, true), None);
        // The index and the picture have to agree on whether a player can start here.
        assert!(picture_is_wrong(&good, 4, false).is_some());
        assert!(picture_is_wrong(&piece(&[0x41, 7]), 4, true).is_some());
        // A short length is three zeros of its own, before the piece, and that is no fault.
        assert_eq!(picture_is_wrong(&piece(&[0x41, 0, 0, 1]), 4, false), None);
        // Cut anywhere but between its two pieces, it no longer fills; cut there it is one whole
        // piece, and it is the index that knows it should be longer.
        for cut in (1..good.len()).filter(|&cut| cut != 11) {
            assert!(
                picture_is_wrong(&good[..cut], 4, true).is_some(),
                "cut at {cut}"
            );
        }
        // Zeros from any place on, as a power cut leaves them. The last two bytes alone can
        // still pass, which is why `proved` lets go of a last sample that ends in a zero.
        for from in 0..good.len() - 2 {
            let mut torn = good.clone();
            torn[from..].fill(0);
            assert!(
                picture_is_wrong(&torn, 4, true).is_some(),
                "zeros from {from}"
            );
        }
        assert!(picture_is_wrong(&[], 4, false).is_some());
        assert!(picture_is_wrong(&piece(&[0x81, 1]), 4, false).is_some());
    }
}
