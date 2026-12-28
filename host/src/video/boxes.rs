//! What is really in an MP4, read from the file's own bytes and from nothing Windows says.
//!
//! An encoder asked for a setting may take it, ignore it, or say it took it. So the profile,
//! the level, the colours, the order of the pictures and the time base are read here from what
//! was written (the plan's 3.3). An MP4 is boxes inside boxes, each with its length and its
//! four-letter kind before it; the pictures' own facts sit deeper, in the H.264 stream.
//!
//! A file cut short, or ending in zeros after a power cut, is an ordinary thing to be handed
//! (S5.4): it is read as far as it makes sense, and where it stops is said.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// The largest index this will hold in memory. Two hours of recording need about ten.
const LARGEST_INDEX: u64 = 512 << 20;

/// More samples than any recording has; two hours are about half a million. A broken index can
/// claim four thousand million in one number.
const MOST_SAMPLES: usize = 10_000_000;

/// One box, for the printed tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub depth: usize,
    pub kind: String,
    pub at: u64,
    pub length: u64,
}

/// One picture or one piece of sound, and where its bytes are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub at: u64,
    pub length: u32,
    /// In the track's own ticks: when it is decoded, and how long it lasts.
    pub time: u64,
    pub lasts: u32,
    /// How much later than its decoding it is shown.
    pub shown_after: i32,
    /// A player can start here.
    pub key: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Pictures,
    Sound,
    Other,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: u32,
    pub kind: Kind,
    /// How many ticks make a second: the time base.
    pub ticks: u32,
    /// Whether the file shifts or trims this track with an edit list.
    pub edited: bool,
    pub samples: Vec<Sample>,
    pub pictures: Option<Pictures>,
    pub sound: Option<Sound>,
    /// The box that describes the stream, `stsd`, whole: what a player needs before the first
    /// sample, and what a file made from this one carries over as it is.
    pub description: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct Pictures {
    pub width: u16,
    pub height: u16,
    /// How many bytes hold each piece's length inside a picture.
    pub(super) length_bytes: usize,
    pub stream: Option<Stream>,
    /// The colours as the container states them, beside what the stream states.
    pub container_colour: Option<Colour>,
    pub order: Order,
}

/// How the pictures lean on each other, counted from their own headers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Order {
    /// Whole by themselves.
    pub whole: usize,
    /// Built on an earlier picture.
    pub forward: usize,
    /// Built on a later one too: B-frames.
    pub both_ways: usize,
    /// No picture header could be read.
    pub unread: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    pub primaries: u16,
    pub transfer: u16,
    pub matrix: u16,
    pub full_range: Option<bool>,
}

impl std::fmt::Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 1 is BT.709 in all three lists, and 2 means that nobody said.
        let said = |n: u16| match n {
            1 => "BT.709".to_string(),
            2 => "unspecified".to_string(),
            5 | 6 => "BT.601".to_string(),
            other => format!("number {other}"),
        };
        write!(
            f,
            "primaries {}, transfer {}, matrix {}, {}",
            said(self.primaries),
            said(self.transfer),
            said(self.matrix),
            match self.full_range {
                Some(true) => "0 to 255",
                Some(false) => "16 to 235",
                None => "range unsaid",
            }
        )
    }
}

/// The H.264 stream's own description of itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stream {
    pub profile: u8,
    pub level: u8,
    pub width: u32,
    pub height: u32,
    /// `Some` when the stream says anything of its colours; the three numbers are 2, unsaid,
    /// when it states only the range.
    pub colour: Option<Colour>,
    /// How many pictures may be shown out of the order they are decoded in, if it says.
    pub reorder: Option<u32>,
    /// The stream's own way of numbering pictures; 2 means none can ever be out of order.
    pub numbering: u32,
}

impl Stream {
    pub fn profile_name(&self) -> String {
        match self.profile {
            66 => "Baseline".to_string(),
            77 => "Main".to_string(),
            100 => "High".to_string(),
            other => format!("profile {other}"),
        }
    }

    pub fn level_name(&self) -> String {
        format!("{}.{}", self.level / 10, self.level % 10)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub rate: u32,
    pub channels: u16,
    /// 2 is AAC-LC, the one everything plays.
    pub kind: u8,
    pub bits_a_second: u32,
}

/// Everything read from one file.
#[derive(Clone, Debug, Default)]
pub struct Walk {
    pub boxes: Vec<Found>,
    pub ticks: u32,
    pub tracks: Vec<Track>,
    /// How many pieces with an index of their own the file is made of.
    pub fragments: usize,
    /// Where and why the reading stopped short of the file's end.
    pub cut: Option<String>,
    /// How far the file read as whole boxes: its length, or where `cut` begins.
    pub read_until: u64,
    /// When the file says it was made, in seconds since 1904.
    pub made: u64,
}

impl Walk {
    pub fn of(file: &Path) -> Result<Walk, String> {
        let opened =
            std::fs::File::open(file).map_err(|err| format!("{}: {err}", file.display()))?;
        walk(&mut std::io::BufReader::new(opened))
            .map_err(|err| format!("{}: {err}", file.display()))
    }

    pub fn track(&self, kind: Kind) -> Option<&Track> {
        self.tracks.iter().find(|t| t.kind == kind)
    }

    /// The file in lines a person reads.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        const SHOWN: usize = 60;
        for found in self.boxes.iter().take(SHOWN) {
            lines.push(format!(
                "{}{} at {}, {} bytes",
                "  ".repeat(found.depth),
                found.kind,
                found.at,
                found.length
            ));
        }
        if self.boxes.len() > SHOWN {
            lines.push(format!("and {} boxes more", self.boxes.len() - SHOWN));
        }
        lines.push(match self.fragments {
            0 => "layout: ordinary, one index".to_string(),
            n => format!("layout: {n} fragments, each with its own index"),
        });
        if let Some(cut) = &self.cut {
            lines.push(format!("cut short: {cut}"));
        }
        for track in &self.tracks {
            lines.push(format!(
                "track {}: {}, time base {} ticks a second (the file's own {}), {} samples, {:.3} s, first at {:.3} s, steps {}{}",
                track.id,
                match track.kind {
                    Kind::Pictures => "pictures",
                    Kind::Sound => "sound",
                    Kind::Other => "something else",
                },
                track.ticks,
                self.ticks,
                track.samples.len(),
                track.seconds(track.end()),
                track.seconds(track.samples.first().map_or(0, |s| s.time)),
                track.steps(),
                if track.edited {
                    ", with an edit list"
                } else {
                    ""
                }
            ));
            if let Some(pictures) = &track.pictures {
                lines.extend(pictures.lines(track));
            }
            if let Some(sound) = &track.sound {
                lines.push(format!(
                    "  sound: {}, {} Hz, {} channels, {} kbit/s",
                    if sound.kind == 2 {
                        "AAC-LC".to_string()
                    } else {
                        format!("AAC of kind {}", sound.kind)
                    },
                    sound.rate,
                    sound.channels,
                    sound.bits_a_second / 1000
                ));
            }
        }
        lines
    }
}

impl Track {
    pub fn seconds(&self, ticks: u64) -> f64 {
        ticks as f64 / f64::from(self.ticks.max(1))
    }

    /// When the last sample ends, in ticks.
    pub fn end(&self) -> u64 {
        self.samples
            .last()
            .map_or(0, |s| s.time.saturating_add(u64::from(s.lasts)))
    }

    /// The longest a player may have to go back for a picture it can start from, in ticks.
    pub fn widest_gap(&self) -> u64 {
        self.samples
            .iter()
            .filter(|s| s.key)
            .map(|s| s.time)
            .chain([self.end()])
            .collect::<Vec<_>>()
            .windows(2)
            .map(|pair| pair[1].saturating_sub(pair[0]))
            .max()
            .unwrap_or(0)
    }

    /// The different lengths its samples have and how many have each, the commonest first.
    fn steps(&self) -> String {
        let mut counted = std::collections::BTreeMap::new();
        for sample in &self.samples {
            *counted.entry(sample.lasts).or_insert(0usize) += 1;
        }
        let mut counted: Vec<_> = counted.into_iter().collect();
        counted.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        let more = counted.len().saturating_sub(4);
        let mut text = counted
            .iter()
            .take(4)
            .map(|(lasts, count)| format!("{lasts} ({count})"))
            .collect::<Vec<_>>()
            .join(", ");
        if more > 0 {
            text.push_str(&format!(" and {more} others"));
        }
        text
    }
}

impl Pictures {
    fn lines(&self, track: &Track) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(match &self.stream {
            Some(stream) => format!(
                "  pictures: H.264 {}, level {}, {}x{} in the stream, {}x{} in the container",
                stream.profile_name(),
                stream.level_name(),
                stream.width,
                stream.height,
                self.width,
                self.height
            ),
            None => format!(
                "  pictures: {}x{}, with no stream description that could be read",
                self.width, self.height
            ),
        });
        let unsaid = || "nothing".to_string();
        lines.push(format!(
            "  colours: the stream says {}; the container says {}",
            self.stream
                .as_ref()
                .and_then(|s| s.colour)
                .map_or_else(unsaid, |c| c.to_string()),
            self.container_colour.map_or_else(unsaid, |c| c.to_string())
        ));
        let late = track
            .samples
            .iter()
            .filter(|s| s.shown_after != track.samples[0].shown_after)
            .count();
        lines.push(format!(
            "  B-frames: {} of {} pictures, {} whole, {} built on an earlier one{}; {} shown out of order",
            self.order.both_ways,
            track.samples.len(),
            self.order.whole,
            self.order.forward,
            if self.order.unread > 0 {
                format!(", {} not read", self.order.unread)
            } else {
                String::new()
            },
            late
        ));
        lines.push(format!(
            "  key frames: {}, never more than {:.3} s apart",
            track.samples.iter().filter(|s| s.key).count(),
            track.seconds(track.widest_gap())
        ));
        lines
    }
}

/// Reads figures off a run of bytes, and says `None` past its end instead of stopping the
/// program: the bytes come from a file that may be broken.
#[derive(Clone, Copy)]
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let taken = self.0.get(..count)?;
        self.0 = &self.0[count..];
        Some(taken)
    }

    fn number(&mut self, count: usize) -> Option<u64> {
        Some(
            self.take(count)?
                .iter()
                .fold(0, |sum, &byte| sum << 8 | u64::from(byte)),
        )
    }

    fn u8(&mut self) -> Option<u8> {
        self.number(1).map(|n| n as u8)
    }

    fn u16(&mut self) -> Option<u16> {
        self.number(2).map(|n| n as u16)
    }

    fn u32(&mut self) -> Option<u32> {
        self.number(4).map(|n| n as u32)
    }

    /// A box's version, and its flags.
    fn version(&mut self) -> Option<(u8, u32)> {
        let both = self.u32()?;
        Some(((both >> 24) as u8, both & 0xff_ffff))
    }

    /// The next box inside: its kind, how far into these bytes its body starts, and the body.
    fn inner(&mut self) -> Option<(&'a [u8], usize, &'a [u8])> {
        let mut head = *self;
        let short = head.u32()?;
        let kind = head.take(4)?;
        let (length, header) = match short {
            0 => (self.0.len(), 8),
            1 => (usize::try_from(head.number(8)?).ok()?, 16),
            n => (n as usize, 8),
        };
        let body = self.0.get(header..length)?;
        self.0 = &self.0[length..];
        Some((kind, header, body))
    }
}

fn name(kind: &[u8]) -> String {
    kind.iter()
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                char::from(b)
            } else {
                '?'
            }
        })
        .collect()
}

/// What a fragment's samples are when it does not say.
#[derive(Clone, Copy, Default)]
struct Usual {
    track: u32,
    lasts: u32,
    length: u32,
    flags: u32,
}

fn walk<R: Read + Seek>(file: &mut R) -> Result<Walk, String> {
    let problem = |err: std::io::Error| err.to_string();
    let end = file.seek(SeekFrom::End(0)).map_err(problem)?;
    let mut walk = Walk::default();
    let mut usual = Vec::new();
    let mut at = 0;
    while at < end {
        let left = end - at;
        let mut head = [0; 16];
        let have = left.min(16) as usize;
        file.seek(SeekFrom::Start(at)).map_err(problem)?;
        file.read_exact(&mut head[..have]).map_err(problem)?;
        if have < 8 {
            walk.cut = Some(format!("{have} stray bytes at {at}"));
            break;
        }
        let kind = [head[4], head[5], head[6], head[7]];
        let short = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
        if short == 0 && kind == [0; 4] {
            walk.cut = Some(format!("zeros from byte {at}, {left} to the end"));
            break;
        }
        let (length, header) = match short {
            // A box of no stated length runs to the end of the file.
            0 => (left, 8),
            1 if have == 16 => (
                u64::from_be_bytes(head[8..].try_into().expect("eight bytes")),
                16,
            ),
            n => (u64::from(n), 8),
        };
        if length < header {
            walk.cut = Some(format!("a box of {length} bytes at {at}"));
            break;
        }
        let kind_name = name(&kind);
        if length > left {
            walk.cut = Some(format!(
                "{kind_name} at {at} is {length} bytes and the file has {left}"
            ));
            break;
        }
        walk.boxes.push(Found {
            depth: 0,
            kind: kind_name.clone(),
            at,
            length,
        });
        if kind == *b"moov" || kind == *b"moof" {
            if length > LARGEST_INDEX {
                return Err(format!("an index of {length} bytes at {at}"));
            }
            let mut body = vec![0; (length - header) as usize];
            file.seek(SeekFrom::Start(at + header)).map_err(problem)?;
            file.read_exact(&mut body).map_err(problem)?;
            // The first fragment's inside is shown; the rest look the same.
            if kind == *b"moov" || walk.fragments == 0 {
                tree(&body, at + header, 1, &mut walk.boxes);
            }
            let read = if kind == *b"moov" {
                whole_index(&body, &mut walk, &mut usual)
            } else {
                walk.fragments += 1;
                fragment_index(&body, at, &usual, &mut walk.tracks)
            };
            if read.is_none() {
                walk.cut = Some(format!("{kind_name} at {at} does not read to its end"));
                break;
            }
        }
        at += length;
    }
    walk.read_until = at.min(end);
    for track in &mut walk.tracks {
        if let Some(pictures) = &mut track.pictures {
            pictures.order = order(file, &track.samples, pictures.length_bytes, end);
        }
    }
    Ok(walk)
}

/// The boxes that hold nothing but other boxes.
const HOLDERS: [&[u8]; 9] = [
    b"trak", b"mdia", b"minf", b"stbl", b"dinf", b"edts", b"mvex", b"traf", b"udta",
];

fn tree(body: &[u8], base: u64, depth: usize, into: &mut Vec<Found>) {
    let mut rest = Bytes(body);
    loop {
        let at = body.len() - rest.0.len();
        let Some((kind, header, inside)) = rest.inner() else {
            return;
        };
        into.push(Found {
            depth,
            kind: name(kind),
            at: base + at as u64,
            length: (header + inside.len()) as u64,
        });
        if HOLDERS.contains(&kind) {
            tree(inside, base + (at + header) as u64, depth + 1, into);
        }
    }
}

/// The first box of this kind among those directly inside.
fn child<'a>(body: &'a [u8], wanted: &[u8]) -> Option<&'a [u8]> {
    let mut rest = Bytes(body);
    while let Some((kind, _, inside)) = rest.inner() {
        if kind == wanted {
            return Some(inside);
        }
    }
    None
}

fn whole_index(body: &[u8], walk: &mut Walk, usual: &mut Vec<Usual>) -> Option<()> {
    let mut rest = Bytes(body);
    while let Some((kind, _, inside)) = rest.inner() {
        match kind {
            b"mvhd" => {
                walk.ticks = ticks(inside)?;
                let mut b = Bytes(inside);
                let (version, _) = b.version()?;
                walk.made = b.number(if version == 1 { 8 } else { 4 })?;
            }
            b"trak" => walk.tracks.push(track(inside)?),
            b"mvex" => {
                let mut extended = Bytes(inside);
                while let Some((kind, _, inside)) = extended.inner() {
                    if kind == b"trex" {
                        let mut b = Bytes(inside);
                        b.version()?;
                        let track = b.u32()?;
                        b.u32()?;
                        usual.push(Usual {
                            track,
                            lasts: b.u32()?,
                            length: b.u32()?,
                            flags: b.u32()?,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    rest.0.is_empty().then_some(())
}

/// The ticks a second out of `mvhd` or `mdhd`, which begin alike.
fn ticks(body: &[u8]) -> Option<u32> {
    let mut b = Bytes(body);
    let (version, _) = b.version()?;
    // When it was made and when it was changed.
    b.take(if version == 1 { 16 } else { 8 })?;
    b.u32()
}

fn track(body: &[u8]) -> Option<Track> {
    let mut b = Bytes(child(body, b"tkhd")?);
    let (version, _) = b.version()?;
    b.take(if version == 1 { 16 } else { 8 })?;
    let id = b.u32()?;
    let media = child(body, b"mdia")?;
    let mut handler = Bytes(child(media, b"hdlr")?);
    handler.take(8)?;
    let kind = match handler.take(4)? {
        b"vide" => Kind::Pictures,
        b"soun" => Kind::Sound,
        _ => Kind::Other,
    };
    let table = child(child(media, b"minf")?, b"stbl")?;
    let described = child(table, b"stsd")?;
    let mut description = (described.len() as u32 + 8).to_be_bytes().to_vec();
    description.extend(b"stsd");
    description.extend(described);
    let mut entries = Bytes(described);
    entries.take(8)?;
    let (mut pictures, mut sound) = (None, None);
    match entries.inner() {
        Some((b"avc1" | b"avc3", _, entry)) => pictures = Some(picture_entry(entry)?),
        Some((b"mp4a", _, entry)) => sound = Some(sound_entry(entry)?),
        _ => {}
    }
    Some(Track {
        id,
        kind,
        ticks: ticks(child(media, b"mdhd")?)?,
        edited: child(body, b"edts").is_some_and(|e| child(e, b"elst").is_some()),
        samples: samples(table)?,
        pictures,
        sound,
        description,
    })
}

fn picture_entry(entry: &[u8]) -> Option<Pictures> {
    let mut b = Bytes(entry);
    b.take(24)?;
    let mut pictures = Pictures {
        width: b.u16()?,
        height: b.u16()?,
        ..Default::default()
    };
    b.take(50)?;
    if let Some(described) = child(b.0, b"avcC") {
        let mut b = Bytes(described);
        b.take(4)?;
        pictures.length_bytes = usize::from(b.u8()? & 3) + 1;
        if b.u8()? & 31 > 0 {
            let length = b.u16()?;
            pictures.stream = stream(b.take(usize::from(length))?);
        }
    }
    if let Some(colour) = child(b.0, b"colr") {
        let mut b = Bytes(colour);
        let kind = b.take(4)?;
        if kind == b"nclx" || kind == b"nclc" {
            pictures.container_colour = Some(Colour {
                primaries: b.u16()?,
                transfer: b.u16()?,
                matrix: b.u16()?,
                full_range: if kind == b"nclx" {
                    Some(b.u8()? >> 7 == 1)
                } else {
                    None
                },
            });
        }
    }
    Some(pictures)
}

fn sound_entry(entry: &[u8]) -> Option<Sound> {
    let mut b = Bytes(entry);
    b.take(16)?;
    let channels = b.u16()?;
    b.take(6)?;
    let mut sound = Sound {
        rate: b.u32()? >> 16,
        channels,
        kind: 0,
        bits_a_second: 0,
    };
    let mut described = Bytes(child(b.0, b"esds")?);
    described.version()?;
    // Descriptions inside descriptions, each a tag, a length seven bits a byte, and a body.
    let open = |b: &mut Bytes, wanted: u8| -> Option<()> {
        if b.u8()? != wanted {
            return None;
        }
        while b.u8()? & 0x80 != 0 {}
        Some(())
    };
    open(&mut described, 3)?;
    described.take(3)?;
    open(&mut described, 4)?;
    described.take(9)?;
    sound.bits_a_second = described.u32()?;
    open(&mut described, 5)?;
    sound.kind = described.u8()? >> 3;
    Some(sound)
}

/// The samples an ordinary index lists. A working file's index lists none.
fn samples(table: &[u8]) -> Option<Vec<Sample>> {
    let mut sizes = Bytes(child(table, b"stsz")?);
    sizes.version()?;
    let every = sizes.u32()?;
    let count = sizes.u32()? as usize;
    if count > MOST_SAMPLES {
        return None;
    }
    let mut made = Vec::with_capacity(count);
    for _ in 0..count {
        made.push(Sample {
            at: 0,
            length: if every > 0 { every } else { sizes.u32()? },
            time: 0,
            lasts: 0,
            shown_after: 0,
            key: true,
        });
    }

    // Which chunk each sample is in, and so where it starts.
    let (mut chunks, wide) = match child(table, b"co64") {
        Some(body) => (Bytes(body), 8),
        None => (Bytes(child(table, b"stco")?), 4),
    };
    chunks.version()?;
    let chunk_count = chunks.u32()?;
    let mut runs = Bytes(child(table, b"stsc")?);
    runs.version()?;
    let mut runs = (0..runs.u32()?)
        .map(|_| {
            let run = (runs.u32()?, runs.u32()?);
            runs.u32()?;
            Some(run)
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .peekable();
    let (mut next, mut in_each) = (0, 0);
    for chunk in 1..=chunk_count {
        if let Some((_, each)) = runs.next_if(|&(first, _)| first == chunk) {
            in_each = each as usize;
        }
        let mut at = chunks.number(wide)?;
        for sample in made.iter_mut().skip(next).take(in_each) {
            sample.at = at;
            at = at.saturating_add(u64::from(sample.length));
            next += 1;
        }
    }
    if next != count {
        return None;
    }

    let mut steps = Bytes(child(table, b"stts")?);
    steps.version()?;
    let (mut time, mut n) = (0, 0);
    for _ in 0..steps.u32()? {
        let (run, lasts) = (steps.u32()? as usize, steps.u32()?);
        for sample in made.iter_mut().skip(n).take(run) {
            sample.time = time;
            sample.lasts = lasts;
            time += u64::from(lasts);
        }
        n += run;
    }
    if let Some(shown) = child(table, b"ctts") {
        let mut b = Bytes(shown);
        b.version()?;
        let mut n = 0;
        for _ in 0..b.u32()? {
            let (run, after) = (b.u32()? as usize, b.u32()? as i32);
            for sample in made.iter_mut().skip(n).take(run) {
                sample.shown_after = after;
            }
            n += run;
        }
    }
    // With no such list every sample is a place to start.
    if let Some(keys) = child(table, b"stss") {
        let mut b = Bytes(keys);
        b.version()?;
        for sample in &mut made {
            sample.key = false;
        }
        for _ in 0..b.u32()? {
            made.get_mut((b.u32()? as usize).checked_sub(1)?)?.key = true;
        }
    }
    Some(made)
}

fn fragment_index(body: &[u8], at: u64, usual: &[Usual], tracks: &mut [Track]) -> Option<()> {
    let mut rest = Bytes(body);
    while let Some((kind, _, inside)) = rest.inner() {
        if kind != b"traf" {
            continue;
        }
        let mut b = Bytes(child(inside, b"tfhd")?);
        let (_, says) = b.version()?;
        let id = b.u32()?;
        let mut usual = usual
            .iter()
            .copied()
            .find(|u| u.track == id)
            .unwrap_or_default();
        let base = if says & 1 != 0 { b.number(8)? } else { at };
        if says & 2 != 0 {
            b.u32()?;
        }
        if says & 8 != 0 {
            usual.lasts = b.u32()?;
        }
        if says & 0x10 != 0 {
            usual.length = b.u32()?;
        }
        if says & 0x20 != 0 {
            usual.flags = b.u32()?;
        }
        let track = tracks.iter_mut().find(|t| t.id == id)?;
        let mut time = match child(inside, b"tfdt") {
            Some(body) => {
                let mut b = Bytes(body);
                let (version, _) = b.version()?;
                b.number(if version == 1 { 8 } else { 4 })?
            }
            None => track.end(),
        };
        let mut place = base;
        let mut runs = Bytes(inside);
        while let Some((kind, _, run)) = runs.inner() {
            if kind != b"trun" {
                continue;
            }
            let mut b = Bytes(run);
            let (_, says) = b.version()?;
            let count = b.u32()?;
            if track.samples.len() + count as usize > MOST_SAMPLES {
                return None;
            }
            if says & 1 != 0 {
                place = base.checked_add_signed(i64::from(b.u32()? as i32))?;
            }
            let first = if says & 4 != 0 { Some(b.u32()?) } else { None };
            for n in 0..count {
                let mut field = |bit: u32, otherwise: u32| {
                    if says & bit != 0 {
                        b.u32()
                    } else {
                        Some(otherwise)
                    }
                };
                let lasts = field(0x100, usual.lasts)?;
                let length = field(0x200, usual.length)?;
                let flags = field(0x400, usual.flags)?;
                let shown_after = field(0x800, 0)? as i32;
                let flags = if n == 0 {
                    first.unwrap_or(flags)
                } else {
                    flags
                };
                track.samples.push(Sample {
                    at: place,
                    length,
                    time,
                    lasts,
                    shown_after,
                    // The bit that says a player may not start here.
                    key: flags & 0x1_0000 == 0,
                });
                place = place.saturating_add(u64::from(length));
                time = time.saturating_add(u64::from(lasts));
            }
        }
    }
    rest.0.is_empty().then_some(())
}

/// Bits, most significant first, as H.264 writes its headers.
struct Bits {
    bytes: Vec<u8>,
    at: usize,
}

impl Bits {
    /// The stream never writes two zero bytes and a small one: it slips a 3 between them, and
    /// here it comes out again.
    fn of(bytes: &[u8]) -> Bits {
        let mut plain = Vec::with_capacity(bytes.len());
        let mut zeros = 0;
        for &byte in bytes {
            if zeros >= 2 && byte == 3 {
                zeros = 0;
                continue;
            }
            zeros = if byte == 0 { zeros + 1 } else { 0 };
            plain.push(byte);
        }
        Bits {
            bytes: plain,
            at: 0,
        }
    }

    fn bit(&mut self) -> Option<u32> {
        let byte = *self.bytes.get(self.at / 8)?;
        let bit = byte >> (7 - self.at % 8) & 1;
        self.at += 1;
        Some(u32::from(bit))
    }

    fn flag(&mut self) -> Option<bool> {
        Some(self.bit()? == 1)
    }

    fn bits(&mut self, count: u32) -> Option<u32> {
        (0..count).try_fold(0u32, |sum, _| Some(sum << 1 | self.bit()?))
    }

    /// A number as long as it needs to be: as many zeros as there are bits after the one.
    fn long(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        Some((1u32 << zeros) - 1 + self.bits(zeros)?)
    }

    /// The same with a sign, the odd ones above zero.
    fn signed(&mut self) -> Option<i64> {
        let n = i64::from(self.long()?);
        Some(if n % 2 == 1 { (n + 1) / 2 } else { -(n / 2) })
    }
}

/// The stream's description of itself, its sequence parameter set (H.264, 7.3.2.1.1 and
/// annex E).
fn stream(unit: &[u8]) -> Option<Stream> {
    let mut b = Bits::of(unit);
    b.bits(8)?;
    let profile = b.bits(8)? as u8;
    b.bits(8)?;
    let level = b.bits(8)? as u8;
    b.long()?;
    let mut chroma = 1;
    if matches!(profile, 100 | 110 | 122 | 244 | 44 | 83 | 86 | 118 | 128) {
        chroma = b.long()?;
        if chroma == 3 {
            b.bit()?;
        }
        b.long()?;
        b.long()?;
        b.bit()?;
        if b.flag()? {
            for list in 0..if chroma == 3 { 12 } else { 8 } {
                if b.flag()? {
                    let (mut last, mut next) = (8i64, 8i64);
                    for _ in 0..if list < 6 { 16 } else { 64 } {
                        if next != 0 {
                            next = (last + b.signed()? + 256) % 256;
                        }
                        last = if next == 0 { last } else { next };
                    }
                }
            }
        }
    }
    b.long()?;
    let numbering = b.long()?;
    if numbering == 0 {
        b.long()?;
    } else if numbering == 1 {
        b.bit()?;
        b.signed()?;
        b.signed()?;
        for _ in 0..b.long()? {
            b.signed()?;
        }
    }
    b.long()?;
    b.bit()?;
    let across = b.long()? + 1;
    let down = b.long()? + 1;
    let frames_only = b.bit()?;
    if frames_only == 0 {
        b.bit()?;
    }
    b.bit()?;
    let mut cut = [0; 4];
    if b.flag()? {
        for side in &mut cut {
            *side = b.long()?;
        }
    }
    let (cut_across, cut_down) = match chroma {
        1 => (2, 2),
        2 => (2, 1),
        _ => (1, 1),
    };
    // In wide numbers, since a broken description can claim any.
    let side = |sixteens: u32, first: u32, last: u32, each: u32| {
        (u64::from(sixteens) * 16)
            .checked_sub((u64::from(first) + u64::from(last)) * u64::from(each))
            .and_then(|pixels| u32::try_from(pixels).ok())
    };
    let field = 2 - frames_only;
    let mut found = Stream {
        profile,
        level,
        width: side(across, cut[0], cut[1], cut_across)?,
        height: side(down.checked_mul(field)?, cut[2], cut[3], cut_down * field)?,
        colour: None,
        reorder: None,
        numbering,
    };
    if !b.flag()? {
        return Some(found);
    }
    // What it says to whoever shows it.
    if b.flag()? && b.bits(8)? == 255 {
        b.bits(32)?;
    }
    if b.flag()? {
        b.bit()?;
    }
    if b.flag()? {
        b.bits(3)?;
        let full = b.flag()?;
        let said = if b.flag()? {
            [b.bits(8)?, b.bits(8)?, b.bits(8)?]
        } else {
            [2; 3]
        };
        found.colour = Some(Colour {
            primaries: said[0] as u16,
            transfer: said[1] as u16,
            matrix: said[2] as u16,
            full_range: Some(full),
        });
    }
    if b.flag()? {
        b.long()?;
        b.long()?;
    }
    if b.flag()? {
        b.bits(32)?;
        b.bits(32)?;
        b.bit()?;
    }
    let mut rated = false;
    for _ in 0..2 {
        if b.flag()? {
            rated = true;
            let kinds = b.long()? + 1;
            b.bits(8)?;
            for _ in 0..kinds {
                b.long()?;
                b.long()?;
                b.bit()?;
            }
            b.bits(20)?;
        }
    }
    if rated {
        b.bit()?;
    }
    b.bit()?;
    if b.flag()? {
        b.bit()?;
        for _ in 0..4 {
            b.long()?;
        }
        found.reorder = Some(b.long()?);
    }
    Some(found)
}

/// Reads every picture's own header and counts how they lean on each other.
fn order<R: Read + Seek>(file: &mut R, samples: &[Sample], length_bytes: usize, end: u64) -> Order {
    let mut order = Order::default();
    for sample in samples {
        let mut worst = None;
        let mut at = sample.at;
        let stop = sample.at.saturating_add(u64::from(sample.length)).min(end);
        while length_bytes > 0 && at.saturating_add(length_bytes as u64) < stop {
            let mut head = [0; 32];
            let have = (stop - at).min(32) as usize;
            if file.seek(SeekFrom::Start(at)).is_err()
                || file.read_exact(&mut head[..have]).is_err()
            {
                break;
            }
            let mut b = Bytes(&head[..have]);
            let Some(length) = b.number(length_bytes) else {
                break;
            };
            // 1 and 5 are the pieces that hold a picture; the rest describe or remark.
            if b.0
                .first()
                .is_some_and(|&first| matches!(first & 31, 1 | 5))
            {
                let mut bits = Bits::of(&b.0[1..]);
                let kind = bits.long().and_then(|_| bits.long());
                // P, B, I, SP and SI, twice over: the second five say the whole picture is so.
                worst = worst.max(match kind.map(|k| k % 5) {
                    Some(1) => Some(2),
                    Some(0 | 3) => Some(1),
                    Some(_) => Some(0),
                    None => None,
                });
            }
            at += length_bytes as u64 + length;
        }
        match worst {
            Some(2) => order.both_ways += 1,
            Some(1) => order.forward += 1,
            Some(_) => order.whole += 1,
            None => order.unread += 1,
        }
    }
    order
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Cursor;

    fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut made = (body.len() as u32 + 8).to_be_bytes().to_vec();
        made.extend_from_slice(kind);
        made.extend_from_slice(body);
        made
    }

    fn figures(all: &[u32]) -> Vec<u8> {
        all.iter().flat_map(|n| n.to_be_bytes()).collect()
    }

    /// Writes bits the way the stream does, so a description can be spelled out field by field.
    #[derive(Default)]
    struct Pen(Vec<bool>);

    impl Pen {
        fn bits(mut self, value: u32, count: u32) -> Pen {
            self.0.extend((0..count).rev().map(|n| value >> n & 1 == 1));
            self
        }

        fn long(self, value: u32) -> Pen {
            let length = 32 - (value + 1).leading_zeros();
            self.bits(0, length - 1).bits(value + 1, length)
        }

        fn bytes(self) -> Vec<u8> {
            self.0
                .chunks(8)
                .map(|eight| {
                    eight
                        .iter()
                        .enumerate()
                        .fold(0, |sum, (n, &on)| sum | u8::from(on) << (7 - n))
                })
                .collect()
        }
    }

    /// High, level 4.2, 1920 by 1088 with eight lines cut off, BT.709 at 16 to 235, one
    /// picture allowed out of order.
    fn described() -> Vec<u8> {
        Pen::default()
            .bits(0x67, 8)
            .bits(100, 8)
            .bits(0, 8)
            .bits(42, 8)
            .long(0)
            .long(1)
            .long(0)
            .long(0)
            .bits(0, 1)
            .bits(0, 1)
            .long(0)
            .long(0)
            .long(4)
            .long(4)
            .bits(0, 1)
            .long(119)
            .long(67)
            .bits(1, 1)
            .bits(1, 1)
            .bits(1, 1)
            .long(0)
            .long(0)
            .long(0)
            .long(4)
            .bits(1, 1)
            .bits(0, 1)
            .bits(0, 1)
            .bits(1, 1)
            .bits(5, 3)
            .bits(0, 1)
            .bits(1, 1)
            .bits(1, 8)
            .bits(1, 8)
            .bits(1, 8)
            .bits(0, 1)
            .bits(0, 1)
            .bits(0, 1)
            .bits(0, 1)
            .bits(0, 1)
            .bits(1, 1)
            .bits(1, 1)
            .long(0)
            .long(0)
            .long(10)
            .long(10)
            .long(1)
            .long(4)
            .bits(1, 1)
            .bytes()
    }

    /// The same bytes as they stand in a file, a 3 slipped in after every two zeros.
    fn guarded(plain: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for &byte in plain {
            if out.ends_with(&[0, 0]) && byte <= 3 {
                out.push(3);
            }
            out.push(byte);
        }
        out
    }

    /// A picture of one piece: its length, its header, and which kind of slice it is.
    fn picture(key: bool, slice: u32) -> Vec<u8> {
        let mut body = vec![if key { 0x65 } else { 0x41 }];
        body.extend(Pen::default().long(0).long(slice).bits(0xff, 8).bytes());
        let mut made = (body.len() as u32).to_be_bytes().to_vec();
        made.extend(body);
        made
    }

    fn picture_description() -> Vec<u8> {
        let words = guarded(&described());
        let mut avcc = vec![1, 100, 0, 42, 0xff, 0xe1];
        avcc.extend((words.len() as u16).to_be_bytes());
        avcc.extend(words);
        let mut entry = vec![0; 24];
        entry.extend(1920u16.to_be_bytes());
        entry.extend(1080u16.to_be_bytes());
        entry.extend(vec![0; 50]);
        entry.extend(boxed(b"avcC", &avcc));
        let mut colour = b"nclx".to_vec();
        colour.extend([0, 1, 0, 1, 0, 6, 0x80]);
        entry.extend(boxed(b"colr", &colour));
        let mut stsd = figures(&[0, 1]);
        stsd.extend(boxed(b"avc1", &entry));
        boxed(b"stsd", &stsd)
    }

    fn trak(table: Vec<u8>) -> Vec<u8> {
        let mut hdlr = figures(&[0, 0]);
        hdlr.extend(b"vide");
        let mdia = [
            boxed(b"mdhd", &figures(&[0, 0, 0, 30_000, 3_000, 0])),
            boxed(b"hdlr", &hdlr),
            boxed(b"minf", &boxed(b"stbl", &table)),
        ]
        .concat();
        boxed(
            b"trak",
            &[
                boxed(b"tkhd", &figures(&[0, 0, 0, 7, 0, 0])),
                boxed(b"mdia", &mdia),
            ]
            .concat(),
        )
    }

    /// Three pictures, the second shown last: whole, built both ways, built forward.
    fn ordinary() -> Vec<u8> {
        let pictures = [picture(true, 7), picture(false, 5), picture(false, 6)];
        let start = boxed(b"ftyp", b"isom").len() as u32 + 8;
        let table = [
            picture_description(),
            boxed(b"stts", &figures(&[0, 1, 3, 1_000])),
            boxed(b"ctts", &figures(&[0, 3, 1, 1_000, 1, 2_000, 1, 0])),
            boxed(b"stss", &figures(&[0, 1, 1])),
            boxed(
                b"stsz",
                &figures(&[
                    0,
                    0,
                    3,
                    pictures[0].len() as u32,
                    pictures[1].len() as u32,
                    pictures[2].len() as u32,
                ]),
            ),
            // Two in the first chunk and one in the second.
            boxed(b"stsc", &figures(&[0, 2, 1, 2, 1, 2, 1, 1])),
            boxed(
                b"stco",
                &figures(&[
                    0,
                    2,
                    start,
                    start + (pictures[0].len() + pictures[1].len()) as u32,
                ]),
            ),
        ]
        .concat();
        [
            boxed(b"ftyp", b"isom"),
            boxed(b"mdat", &pictures.concat()),
            boxed(
                b"moov",
                &[boxed(b"mvhd", &figures(&[0, 0, 0, 600, 60])), trak(table)].concat(),
            ),
        ]
        .concat()
    }

    /// The same three pictures, two in the first piece and one in the second.
    /// A file in two fragments, three pictures in all. `kept.rs` tears it too.
    pub(in crate::video) fn fragmented() -> Vec<u8> {
        let table = [
            picture_description(),
            boxed(b"stts", &figures(&[0, 0])),
            boxed(b"stsz", &figures(&[0, 0, 0])),
            boxed(b"stsc", &figures(&[0, 0])),
            boxed(b"stco", &figures(&[0, 0])),
        ]
        .concat();
        let mut file = [
            boxed(b"ftyp", b"isom"),
            boxed(
                b"moov",
                &[
                    boxed(b"mvhd", &figures(&[0, 0, 0, 600, 0])),
                    trak(table),
                    boxed(
                        b"mvex",
                        &boxed(b"trex", &figures(&[0, 7, 1, 1_000, 0, 0x1_0000])),
                    ),
                ]
                .concat(),
            ),
        ]
        .concat();
        for (n, pictures) in [
            vec![picture(true, 7), picture(false, 5)],
            vec![picture(false, 5)],
        ]
        .into_iter()
        .enumerate()
        {
            let mut run = vec![0x0000_0205, pictures.len() as u32, 0];
            run.push(if n == 0 { 0 } else { 0x1_0000 });
            run.extend(pictures.iter().map(|p| p.len() as u32));
            let build = |offset: u32| {
                let mut run = run.clone();
                run[2] = offset;
                boxed(
                    b"moof",
                    &[
                        boxed(b"mfhd", &figures(&[0, n as u32 + 1])),
                        boxed(
                            b"traf",
                            &[
                                boxed(b"tfhd", &figures(&[0x2_0000, 7])),
                                boxed(b"tfdt", &figures(&[0, n as u32 * 2_000])),
                                boxed(b"trun", &figures(&run)),
                            ]
                            .concat(),
                        ),
                    ]
                    .concat(),
                )
            };
            let head = build(0).len() as u32;
            file.extend(build(head + 8));
            file.extend(boxed(b"mdat", &pictures.concat()));
        }
        file
    }

    fn read(bytes: &[u8]) -> Walk {
        walk(&mut Cursor::new(bytes)).expect("a walk")
    }

    #[test]
    fn the_stream_says_its_profile_size_colours_and_order() {
        let stream = stream(&guarded(&described())).expect("a description");
        assert_eq!(stream.profile_name(), "High");
        assert_eq!(stream.level_name(), "4.2");
        assert_eq!((stream.width, stream.height), (1920, 1080));
        assert_eq!(
            stream.colour,
            Some(Colour {
                primaries: 1,
                transfer: 1,
                matrix: 1,
                full_range: Some(false),
            })
        );
        assert_eq!(stream.reorder, Some(1));
    }

    #[test]
    fn an_ordinary_file_is_read_to_its_pictures() {
        let walk = read(&ordinary());
        assert_eq!(walk.cut, None);
        assert_eq!((walk.ticks, walk.fragments), (600, 0));
        let track = walk.track(Kind::Pictures).expect("pictures");
        assert_eq!((track.id, track.ticks), (7, 30_000));
        assert_eq!(
            track.samples.iter().map(|s| s.time).collect::<Vec<_>>(),
            [0, 1_000, 2_000]
        );
        assert_eq!(
            track.samples.iter().map(|s| s.key).collect::<Vec<_>>(),
            [true, false, false]
        );
        let pictures = track.pictures.as_ref().expect("their description");
        assert_eq!(
            pictures.order,
            Order {
                whole: 1,
                forward: 1,
                both_ways: 1,
                unread: 0
            }
        );
        // The container is told BT.601 at 0 to 255 on purpose, and must not be taken for the
        // stream, which says BT.709 at 16 to 235.
        let said = pictures.container_colour.expect("a colour box");
        assert_eq!((said.matrix, said.full_range), (6, Some(true)));
    }

    #[test]
    fn a_file_in_pieces_is_read_to_the_same_pictures() {
        let walk = read(&fragmented());
        assert_eq!((walk.cut, walk.fragments), (None, 2));
        let track = walk.tracks.first().expect("a track");
        assert_eq!(
            track
                .samples
                .iter()
                .map(|s| (s.time, s.lasts, s.key))
                .collect::<Vec<_>>(),
            [
                (0, 1_000, true),
                (1_000, 1_000, false),
                (2_000, 1_000, false)
            ]
        );
        assert_eq!(
            track.pictures.as_ref().expect("their description").order,
            Order {
                whole: 1,
                forward: 2,
                both_ways: 0,
                unread: 0
            }
        );
    }

    #[test]
    fn a_file_cut_anywhere_is_read_as_far_as_it_goes_and_never_a_panic() {
        for whole in [ordinary(), fragmented()] {
            for length in 0..whole.len() {
                let _ = read(&whole[..length]);
            }
        }
        // Cut inside the second piece's pictures: the first piece and the index of the second
        // are there, and the cut is said.
        let whole = fragmented();
        let walk = read(&whole[..whole.len() - 3]);
        assert_eq!(walk.fragments, 2);
        assert!(walk.cut.expect("a cut").starts_with("mdat"));
    }

    #[test]
    fn zeros_after_a_power_cut_are_the_end_and_not_a_box() {
        let mut bytes = fragmented();
        let end = bytes.len();
        bytes.extend([0; 5_000]);
        let walk = read(&bytes);
        assert_eq!(walk.fragments, 2);
        assert_eq!(
            walk.cut,
            Some(format!("zeros from byte {end}, 5000 to the end"))
        );
    }

    /// One byte broken, and a whole number made as large as it goes, which is what makes a sum
    /// run over.
    #[test]
    fn a_broken_number_anywhere_is_never_a_panic() {
        for whole in [ordinary(), fragmented()] {
            for at in 0..whole.len() {
                for (value, long) in [(0, 1), (1, 1), (0x7f, 1), (0xff, 1), (0xff, 4), (0xff, 8)] {
                    let mut broken = whole.clone();
                    for byte in broken.iter_mut().skip(at).take(long) {
                        *byte = value;
                    }
                    if let Ok(walk) = walk(&mut Cursor::new(&broken)) {
                        walk.lines();
                    }
                }
            }
        }
    }
}
