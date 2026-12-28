//! S5.4's gate: a recording that survives (the plan's 3.6).
//!
//! `--video-survive <folder>` ends recording programs in the middle, as a crash would, and
//! holds what is left on disk against what had been recorded by then; rewrites long working
//! files into kept ones, by Recon's own rewriter and by Windows' beside it, and holds every
//! sample of the kept file against the working file's; does the same past four gigabytes;
//! ends the rewriting itself in the middle; and tears working files the ways a power cut can.
//! `--only kill|keep|big|torn` runs one part. `--unproved` keeps torn files without proving
//! their samples first, to see the checks notice. The folder is for the run's files, some of
//! them gigabytes, and nothing in it is needed afterwards.
//!
//! A working file is kept in one of two ways, and the gate does both. At Stop, where this
//! very run closed the file, it is kept as it is. Found at a later start, it is proved first,
//! whether the writer closed it or not.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::MediaFoundation::*;

use super::boxes::{Kind, Sample, Track, Walk};
use super::check::{hold, write, Wanted};
use super::judge::Tally;
use super::kept::{Skim, Working};
use super::media::Media;
use super::path::{attributes, Container, Step};

/// How the long working files of this gate are written: as a recording's will be.
const WORKING: Container = Container::Direct { fragment: None };

/// What `--video-survive` was asked for.
pub struct Asked {
    pub folder: PathBuf,
    pub only: Option<String>,
    pub unproved: bool,
}

pub fn run(asked: &Asked) -> i32 {
    let mut tally = Tally::default();
    let all = |media: &Media, tally: &mut Tally| -> Result<(), String> {
        std::fs::create_dir_all(&asked.folder).map_err(|err| format!("the folder: {err}"))?;
        let wanted = |part: &str| asked.only.as_deref().is_none_or(|only| only == part);
        if wanted("kill") {
            kills(asked, media, tally)?;
        }
        if wanted("keep") {
            keeps(asked, media, tally)?;
        }
        if wanted("big") {
            big(asked, media, tally)?;
        }
        if wanted("torn") {
            torn(asked, media, tally)?;
        }
        Ok(())
    };
    match Media::start() {
        Ok(media) => {
            if let Err(err) = all(&media, &mut tally) {
                tally.check(false, &err);
            }
        }
        Err(why) => tally.check(false, &why.to_string()),
    }
    tally.code()
}

/// `--video-keep <working file> --into <kept file>`: what Recon does with a working file it
/// finds at a start, after a crash or a power cut, in a program of its own so that it can be
/// ended half way: the file is proved, then kept. With `--at-stop` it is kept without proving,
/// as at Stop. The kept file is written under another name and given its own only once it is
/// whole.
pub fn keep(working: &Path, kept: &Path, at_stop: bool) -> i32 {
    let done = || -> Result<(), String> {
        let found = Working::open(working)?;
        let found = if at_stop {
            found
        } else {
            found.proved(working)?
        };
        let unfinished = kept.with_extension("tmp.mp4");
        found.keep(working, &unfinished)?;
        std::fs::rename(&unfinished, kept).map_err(|err| format!("the kept file named: {err}"))
    };
    match done() {
        Ok(()) => 0,
        Err(err) => {
            println!("FAIL {err}");
            1
        }
    }
}

fn megabytes(file: &Path) -> f64 {
    std::fs::metadata(file).map_or(0.0, |it| it.len() as f64 / 1e6)
}

/// This program started again with other words, its output to be read.
fn again(words: &[&str]) -> Result<std::process::Child, String> {
    let program = std::env::current_exe().map_err(|err| err.to_string())?;
    Command::new(program)
        .args(words)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|err| format!("this program started again: {err}"))
}

/// What another program may do with a working file while it is being written: read it, and
/// write to it, which is what it takes to have Windows put it on the disk from outside.
fn shared(file: &Path) -> String {
    let read = match File::open(file) {
        Ok(_) => "it can be read meanwhile".to_string(),
        Err(err) => format!("it cannot be read meanwhile ({err})"),
    };
    let written = match std::fs::OpenOptions::new().write(true).open(file) {
        Ok(_) => "it can be opened for writing a second time".to_string(),
        Err(err) => format!("it cannot be opened for writing a second time ({err})"),
    };
    format!("{read}; {written}")
}

/// Has Windows put a file on the disk every two seconds, through a handle of this program's
/// own, until told to stop: what Recon would do beside its own recording, so that a power cut
/// costs seconds and not whatever Windows had not got round to. Says how long each took.
fn flushing(file: &Path, stop: &std::sync::atomic::AtomicBool) -> String {
    use std::sync::atomic::Ordering;
    let other = match std::fs::OpenOptions::new().write(true).open(file) {
        Ok(other) => other,
        Err(err) => return format!("not opened a second time, {err}"),
    };
    let mut took: Vec<f64> = Vec::new();
    let mut next = Instant::now() + Duration::from_secs(2);
    while !stop.load(Ordering::SeqCst) {
        if Instant::now() < next {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        next += Duration::from_secs(2);
        let since = Instant::now();
        if let Err(err) = other.sync_all() {
            return format!("not put on the disk, {err}");
        }
        took.push(since.elapsed().as_secs_f64() * 1000.0);
    }
    if took.is_empty() {
        return "ended before the first time".to_string();
    }
    format!(
        "put on the disk {} times, in {:.1} ms on average and {:.1} at the most",
        took.len(),
        took.iter().sum::<f64>() / took.len() as f64,
        took.iter().copied().fold(0.0, f64::max)
    )
}

/// Records into `file` in a program of its own, fed by the clock, and ends that program, as
/// the task manager would, so many seconds after its first picture. Says how long it ran.
pub(super) fn killed(file: &Path, how: &[&str], after: f64, flushed: bool) -> Result<f64, String> {
    let name = file.display().to_string();
    let mut words = vec!["--video-make", &name, "--paced", "--seconds", "100"];
    words.extend(how);
    let mut child = again(&words)?;
    let mut said = BufReader::new(child.stdout.take().ok_or("its output")?);
    let mut line = String::new();
    while line.trim() != "feeding" {
        line.clear();
        if said.read_line(&mut line).map_err(|err| err.to_string())? == 0 {
            return Err("the recording ended before its first picture".to_string());
        }
    }
    let since = Instant::now();
    let stop = std::sync::atomic::AtomicBool::new(false);
    let ran = std::thread::scope(|scope| {
        let flusher = flushed.then(|| scope.spawn(|| flushing(file, &stop)));
        if after >= 10.0 {
            std::thread::sleep(Duration::from_secs(1));
            println!("the working file while it is written: {}", shared(file));
        }
        std::thread::sleep(Duration::from_secs_f64(after).saturating_sub(since.elapsed()));
        let ended = child.kill().map_err(|err| format!("ending it: {err}"));
        let ran = since.elapsed().as_secs_f64();
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(said) = flusher.and_then(|flusher| flusher.join().ok()) {
            println!("meanwhile, through a second handle: {said}");
        }
        ended.map(|()| ran)
    })?;
    let _ = child.wait();
    Ok(ran)
}

/// The longest stretch of pictures the writer put in one fragment, in seconds. Within a
/// fragment the pictures lie one after the other; the next fragment's begin further on.
fn longest_fragment(track: &Track) -> f64 {
    let (mut longest, mut this, mut next) = (0u64, 0u64, 0u64);
    for sample in &track.samples {
        if sample.at != next {
            this = 0;
        }
        this += u64::from(sample.lasts);
        longest = longest.max(this);
        next = sample.at + u64::from(sample.length);
    }
    track.seconds(longest)
}

/// What a kept file has that its working file has not, or the other way round.
struct Compared {
    samples: usize,
    bytes: u64,
    differ: Vec<String>,
    /// Whether the kept file is one index and then the samples, and nothing else.
    front: bool,
}

/// Holds a kept file against the samples a working file was found to have: as many in each
/// track, each at its time, as long, as large, a place to start or not, and the same bytes.
fn compared(found: &Working, from: &Path, kept: &Path) -> Result<Compared, String> {
    let walk = Walk::of(kept)?;
    let (mut one, mut other) = (Skim::open(from)?, Skim::open(kept)?);
    let bytes_of = |file: &mut Skim, sample: &Sample| {
        let mut bytes = vec![0; sample.length as usize];
        file.read(sample.at, &mut bytes).map(|()| bytes).ok()
    };
    let mut result = Compared {
        samples: 0,
        bytes: 0,
        differ: Vec::new(),
        front: walk.cut.is_none()
            && walk.fragments == 0
            && walk
                .boxes
                .iter()
                .filter(|found| found.depth == 0)
                .map(|found| found.kind.as_str())
                .eq(["ftyp", "moov", "mdat"]),
    };
    for track in found.tracks() {
        let Some(theirs) = walk.tracks.iter().find(|t| t.kind == track.kind) else {
            result.differ.push(format!("no track of {:?}", track.kind));
            continue;
        };
        if (theirs.samples.len(), theirs.ticks) != (track.samples.len(), track.ticks) {
            result.differ.push(format!(
                "{:?}: {} samples at {} ticks a second for {} at {}",
                track.kind,
                theirs.samples.len(),
                theirs.ticks,
                track.samples.len(),
                track.ticks
            ));
        }
        // How many differ in when they begin, in how long they last, in being a place to
        // start from, in their length or their order, and in their bytes.
        let mut differ = [0usize; 5];
        for (ours, its) in track.samples.iter().zip(&theirs.samples) {
            let before = differ;
            differ[0] += usize::from(ours.time != its.time);
            differ[1] += usize::from(ours.lasts != its.lasts);
            differ[2] += usize::from(ours.key != its.key);
            differ[3] +=
                usize::from((ours.length, ours.shown_after) != (its.length, its.shown_after));
            // Bytes that cannot be read are never the same bytes.
            if differ == before {
                let read = (bytes_of(&mut one, ours), bytes_of(&mut other, its));
                differ[4] += usize::from(!matches!(read, (Some(a), Some(b)) if a == b));
            }
            if differ == before {
                result.samples += 1;
                result.bytes += u64::from(ours.length);
            }
        }
        if differ != [0; 5] {
            result.differ.push(format!(
                "of {} {}, {} begin at another time, {} last another time, {} are a place to start in one file and not in the other, {} are of another length, {} hold other bytes",
                track.samples.len(),
                if track.kind == Kind::Pictures { "pictures" } else { "pieces of sound" },
                differ[0], differ[1], differ[2], differ[3], differ[4]
            ));
        }
    }
    Ok(result)
}

/// How many samples of each track end in a zero byte. A last sample that does is let go when a
/// file is recovered, so this is what that rule costs.
fn ending_in_zero(found: &Working, file: &Path) -> Result<String, String> {
    let mut bytes = Skim::open(file)?;
    let mut said = Vec::new();
    for track in found.tracks() {
        let mut zeros = 0;
        for sample in &track.samples {
            let mut end = [1];
            let read = bytes.read(sample.at + u64::from(sample.length) - 1, &mut end);
            zeros += usize::from(read.is_ok() && end[0] == 0);
        }
        said.push(format!(
            "{zeros} of {} {}",
            track.samples.len(),
            if track.kind == Kind::Pictures {
                "pictures"
            } else {
                "pieces of sound"
            }
        ));
    }
    Ok(format!("{} end in a zero byte", said.join(" and ")))
}

/// The check every kept file of Recon's own has to pass.
fn same(found: &Working, from: &Path, kept: &Path, tally: &mut Tally) -> Result<(), String> {
    let compared = compared(found, from, kept)?;
    tally.check(
        compared.differ.is_empty() && compared.front,
        &format!(
            "the kept file is the working file's samples and nothing else: {} samples, {:.1} MB, each at its own time and the same to the last byte; one index, at the front{}",
            compared.samples,
            compared.bytes as f64 / 1e6,
            if compared.differ.is_empty() {
                String::new()
            } else {
                format!(": {}", compared.differ.join("; "))
            }
        ),
    );
    Ok(())
}

/// A file read by Windows with nothing decoded: each picture's time and how long it lasts, in
/// ten-millionths of a second.
fn as_windows_reads(_media: &Media, file: &Path) -> Result<Vec<(i64, i64)>, String> {
    let name = HSTRING::from(file);
    let pictures = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    let mut read = Vec::new();
    unsafe {
        let reader = MFCreateSourceReaderFromURL(PCWSTR(name.as_ptr()), None)
            .step("opened by Windows' reader")?;
        loop {
            let (mut flags, mut time, mut sample) = (0, 0, None);
            reader
                .ReadSample(
                    pictures,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut time),
                    Some(&mut sample),
                )
                .step("read by Windows' reader")?;
            if let Some(sample) = sample {
                read.push((time, sample.GetSampleDuration().unwrap_or(0)));
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(read);
            }
        }
    }
}

/// What Windows' reader makes of a file, in one line, against the pictures Recon found in it.
fn windows_on(media: &Media, file: &Path, track: &Track) -> String {
    match as_windows_reads(media, file) {
        Err(err) => format!("refused, {err}"),
        Ok(read) => {
            let ticks = i128::from(track.ticks.max(1));
            let ours = |sample: &Sample| (i128::from(sample.time) * 10_000_000 / ticks) as i64;
            let early = read
                .iter()
                .zip(&track.samples)
                .filter(|(theirs, sample)| theirs.0 != ours(sample))
                .count();
            let furthest = read
                .iter()
                .zip(&track.samples)
                .map(|(theirs, sample)| (theirs.0 - ours(sample)).abs())
                .max()
                .unwrap_or(0);
            format!(
                "{} pictures for Recon's {}; {early} of them at another time than the file says, the furthest by {:.3} ms",
                read.len(),
                track.samples.len(),
                furthest as f64 / 1e4
            )
        }
    }
}

/// The plan's first route: Windows' reader hands each compressed sample to Windows' writer,
/// which writes an ordinary file. Nothing is decoded and nothing encoded.
fn by_windows(_media: &Media, from: &Path, into: &Path) -> Result<(), String> {
    let (from, into) = (HSTRING::from(from), HSTRING::from(into));
    unsafe {
        let reader = MFCreateSourceReaderFromURL(PCWSTR(from.as_ptr()), None)
            .step("opened by Windows' reader")?;
        let how = attributes(2)?;
        how.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)
            .step("the writer told not to wait")?;
        how.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)
            .step("the writer told the file's kind")?;
        let writer = MFCreateSinkWriterFromURL(PCWSTR(into.as_ptr()), None, &how)
            .step("opened by Windows' writer")?;
        let mut streams = Vec::new();
        while let Ok(kind) = reader.GetNativeMediaType(streams.len() as u32, 0) {
            let stream = writer.AddStream(&kind).step("a track")?;
            writer
                .SetInputMediaType(stream, &kind, None)
                .step("a track taken as it is")?;
            streams.push((stream, false));
        }
        writer.BeginWriting().step("the writing begun")?;
        while streams.iter().any(|(_, ended)| !ended) {
            let (mut actual, mut flags, mut time, mut sample) = (0, 0, 0, None);
            reader
                .ReadSample(
                    MF_SOURCE_READER_ANY_STREAM.0 as u32,
                    0,
                    Some(&mut actual),
                    Some(&mut flags),
                    Some(&mut time),
                    Some(&mut sample),
                )
                .step("read by Windows' reader")?;
            let Some(stream) = streams.get_mut(actual as usize) else {
                return Err("a sample of a track nobody named".to_string());
            };
            if let Some(sample) = sample {
                writer
                    .WriteSample(stream.0, &sample)
                    .step("written by Windows' writer")?;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                stream.1 = true;
            }
        }
        writer.Finalize().step("closed by Windows' writer")
    }
}

/// Keeps a working file as Recon will, under its lasting name only once it is whole, and holds
/// the kept file against it. `at_stop` is whether this run closed the file itself just now:
/// only then is it kept without proving. Found at a later start it is proved, the writer's own
/// last box at its end or not: that box says the file was closed, not that it is on the disk.
fn recover(
    asked: &Asked,
    working: &Path,
    kept: &Path,
    at_stop: bool,
    tally: &mut Tally,
) -> Result<Working, String> {
    let found = Working::open(working)?;
    let found = if at_stop || asked.unproved {
        found
    } else {
        found.proved(working)?
    };
    let unfinished = kept.with_extension("tmp.mp4");
    let written = found.keep(working, &unfinished)?;
    std::fs::rename(&unfinished, kept).map_err(|err| format!("the kept file named: {err}"))?;
    tally.check(
        written.stretched == 0,
        &format!(
            "kept: {} pictures and {} pieces of sound, {:.2} s, {:.1} MB; no sample had to last longer than it said{}",
            written.pictures,
            written.sound,
            found.seconds(),
            written.bytes as f64 / 1e6,
            match &found.stopped {
                Some(why) => format!("; the working file stopped at {why}"),
                None => String::new(),
            }
        ),
    );
    same(&found, working, kept, tally)?;
    Ok(found)
}

fn pictures(found: &Working) -> Result<&Track, String> {
    found
        .tracks()
        .iter()
        .find(|track| track.kind == Kind::Pictures)
        .ok_or_else(|| "a track of pictures".to_string())
}

/// Recordings ended in the middle, each held against what had been recorded by then.
fn kills(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    for (way, name, how) in [
        (
            "Windows' own file under the writer",
            "own",
            &["--fragmented"][..],
        ),
        (
            "a file of Recon's own opening under a sink of its own making, put on the disk every two seconds",
            "direct",
            &["--direct"],
        ),
    ] {
        for after in [2.0, 10.0, 60.0] {
            let working = asked.folder.join(format!("killed-{name}-{after}.part.mp4"));
            let kept = working.with_extension("").with_extension("mp4");
            println!("=== {way}, to be ended after {after} s");
            let ran = killed(&working, how, after, name == "direct")?;
            println!("ended {ran:.2} s after its first picture");
            let found = recover(asked, &working, &kept, false, tally)?;
            let track = pictures(&found)?;
            let fragment = longest_fragment(track);
            tally.check(
                !found.closed && found.seconds() >= ran - fragment - 1.0,
                &format!(
                    "all but the last moments are there: {:.2} s of {ran:.2}, where one fragment is {fragment:.2} s at the most and a second more is allowed",
                    found.seconds()
                ),
            );
            println!(
                "Windows' reader on the working file as it was left: {}",
                windows_on(media, &working, track)
            );
            hold(&kept, None, false, true, tally)?;
        }
    }
    // The sink's own setting, reached only when Recon makes the sink itself.
    let told = asked.folder.join("a-second-a-fragment.part.mp4");
    write(
        &Wanted {
            seconds: 12,
            container: Container::Direct {
                fragment: Some(10_000_000),
            },
            ..Wanted::plain(told.clone(), (1920, 1080))
        },
        tally,
    )?;
    let fragment = longest_fragment(pictures(&Working::open(&told)?)?);
    tally.check(
        (1.0..1.5).contains(&fragment),
        &format!(
            "told a second a fragment at the least, the sink makes them {fragment:.2} s at the longest, where it makes them 0.30 untold"
        ),
    );
    Ok(())
}

/// Long working files rewritten, by Recon and by Windows, timed and held sample by sample.
fn keeps(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    for minutes in [10, 60] {
        let working = asked.folder.join(format!("{minutes}-minutes.part.mp4"));
        let kept = asked.folder.join(format!("{minutes}-minutes.mp4"));
        println!("=== a recording of {minutes} minutes");
        write(
            &Wanted {
                seconds: minutes * 60,
                container: WORKING,
                ..Wanted::plain(working.clone(), (1920, 1080))
            },
            tally,
        )?;
        let since = Instant::now();
        let found = recover(asked, &working, &kept, true, tally)?;
        println!(
            "Recon's own rewriting of {:.1} MB took {:.2} s, the comparing with it",
            megabytes(&working),
            since.elapsed().as_secs_f64()
        );
        let since = Instant::now();
        let opened = Working::open(&working)?;
        let read = since.elapsed().as_secs_f64();
        opened.keep(&working, &kept.with_extension("again.mp4"))?;
        println!(
            "the rewriting alone: {:.2} s, {read:.2} of it reading the fragments' indexes",
            since.elapsed().as_secs_f64()
        );
        tally.check(
            found.closed && found.stopped.is_none(),
            "the writer closed the working file itself, and it reads to its end",
        );
        let since = Instant::now();
        let proved = Working::open(&working)?.proved(&working)?;
        let count =
            |found: &Working| -> usize { found.tracks().iter().map(|t| t.samples.len()).sum() };
        tally.check(
            count(&proved) == count(&found),
            &format!(
                "proving every sample of a whole file lets none of them go: {} of {}, in {:.2} s",
                count(&proved),
                count(&found),
                since.elapsed().as_secs_f64()
            ),
        );

        println!("{}", ending_in_zero(&found, &working)?);

        let theirs = asked.folder.join(format!("{minutes}-minutes.windows.mp4"));
        let since = Instant::now();
        match by_windows(media, &working, &theirs) {
            Err(err) => println!("Windows' own rewriting: refused, {err}"),
            Ok(()) => {
                let took = since.elapsed().as_secs_f64();
                let compared = compared(&found, &working, &theirs)?;
                println!(
                    "Windows' own rewriting took {took:.2} s: {} samples the same, {}; its index {}",
                    compared.samples,
                    if compared.differ.is_empty() {
                        "none differ".to_string()
                    } else {
                        compared.differ.join("; ")
                    },
                    if compared.front { "is at the front" } else { "is not at the front" }
                );
            }
        }
        println!(
            "Windows' reader on the working file: {}",
            windows_on(media, &working, pictures(&found)?)
        );
        println!(
            "Windows' reader on the kept file: {}",
            windows_on(media, &kept, pictures(&found)?)
        );
        hold(&kept, None, false, false, tally)?;
    }
    Ok(())
}

/// A working file past four gigabytes, and its rewriting ended in the middle twelve times.
fn big(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let working = asked.folder.join("big.part.mp4");
    let kept = asked.folder.join("big.mp4");
    println!("=== a working file past four gigabytes");
    write(
        &Wanted {
            seconds: 120,
            noisy: true,
            container: WORKING,
            ..Wanted::plain(working.clone(), (4096, 1152))
        },
        tally,
    )?;
    let length = std::fs::metadata(&working).map_or(0, |it| it.len());
    tally.check(
        length > u64::from(u32::MAX),
        &format!(
            "the working file is {:.2} GB, past four",
            length as f64 / 1e9
        ),
    );
    let since = Instant::now();
    let found = recover(asked, &working, &kept, true, tally)?;
    println!(
        "Recon's own rewriting and the comparing took {:.2} s",
        since.elapsed().as_secs_f64()
    );
    tally.check(
        found.closed && found.stopped.is_none(),
        "the writer closed the working file itself, and it reads to its end",
    );
    println!(
        "Windows' reader on the working file: {}",
        windows_on(media, &working, pictures(&found)?)
    );
    println!(
        "Windows' reader on the kept file: {}",
        windows_on(media, &kept, pictures(&found)?)
    );
    println!("{}", ending_in_zero(&found, &working)?);
    let theirs = asked.folder.join("big.windows.mp4");
    let since = Instant::now();
    match by_windows(media, &working, &theirs) {
        Err(err) => println!("Windows' own rewriting: refused, {err}"),
        Ok(()) => {
            let took = since.elapsed().as_secs_f64();
            let compared = compared(&found, &working, &theirs)?;
            println!(
                "Windows' own rewriting took {took:.2} s: {} samples the same, {}",
                compared.samples,
                if compared.differ.is_empty() {
                    "none differ".to_string()
                } else {
                    compared.differ.join("; ")
                }
            );
        }
    }
    let _ = std::fs::remove_file(&theirs);
    hold(&kept, None, false, false, tally)?;

    // The rewriting itself, as at Stop, ended at twelve moments. Then, as at the next start,
    // the working file is proved and the rewriting left to finish.
    let again_kept = asked.folder.join("big.again.mp4");
    let unfinished = again_kept.with_extension("tmp.mp4");
    let words = [
        "--video-keep".to_string(),
        working.display().to_string(),
        "--into".to_string(),
        again_kept.display().to_string(),
        "--at-stop".to_string(),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let at_a_start = &words[..4];
    let whole = |words: &[&str]| -> Result<f64, String> {
        let since = Instant::now();
        let ended = again(words)?.wait().map_err(|err| err.to_string())?;
        if !ended.success() {
            return Err("the rewriting in a program of its own failed".to_string());
        }
        Ok(since.elapsed().as_secs_f64())
    };
    let _ = std::fs::remove_file(&again_kept);
    let takes = whole(&words)?;
    let (mut named, mut left_over) = (0, 0);
    for moment in 1..=12 {
        let _ = std::fs::remove_file(&again_kept);
        let mut child = again(&words)?;
        std::thread::sleep(Duration::from_secs_f64(takes * f64::from(moment) / 13.0));
        let _ = child.kill();
        let _ = child.wait();
        // A kept file under its lasting name is whole, or the name was given too early.
        if again_kept.exists() {
            named += 1;
            if !alike(&kept, &again_kept)? {
                return Err(format!(
                    "ended at moment {moment}, the file under the lasting name is not whole"
                ));
            }
        }
        left_over += usize::from(unfinished.exists());
    }
    let _ = std::fs::remove_file(&again_kept);
    let proved = whole(at_a_start)?;
    tally.check(
        alike(&kept, &again_kept)?
            && !unfinished.exists()
            && std::fs::metadata(&working).map_or(0, |it| it.len()) == length,
        &format!(
            "the rewriting ended at twelve moments of its {takes:.1} s: a file under the lasting name only when whole, {named} times, an unfinished one left {left_over} times; proved and done once more, as at the next start, in {proved:.1} s, it is the first rewriting to the last byte, and the working file is as long as it was"
        ),
    );
    Ok(())
}

/// Whether two files hold the same bytes.
fn alike(one: &Path, other: &Path) -> Result<bool, String> {
    let open = |file: &Path| File::open(file).map_err(|err| format!("{}: {err}", file.display()));
    let (mut one, mut other) = (open(one)?, open(other)?);
    let (mut a, mut b) = (vec![0; 1 << 22], vec![0; 1 << 22]);
    loop {
        let read = read_full(&mut one, &mut a)?;
        if read != read_full(&mut other, &mut b)? || a[..read] != b[..read] {
            return Ok(false);
        }
        if read == 0 {
            return Ok(true);
        }
    }
}

fn read_full(file: &mut File, into: &mut [u8]) -> Result<usize, String> {
    let mut have = 0;
    while have < into.len() {
        match file
            .read(&mut into[have..])
            .map_err(|err| err.to_string())?
        {
            0 => break,
            more => have += more,
        }
    }
    Ok(have)
}

/// Working files torn the ways a crash and a power cut can tear them.
fn torn(asked: &Asked, media: &Media, tally: &mut Tally) -> Result<(), String> {
    let whole = asked.folder.join("torn-whole.part.mp4");
    let ran = killed(&whole, &["--direct"], 12.0, true)?;
    println!("=== a recording ended {ran:.2} s after its first picture, and then torn");
    // Ended by force, a file can stop in the middle of a fragment. The tearing starts from one
    // that ends with its last whole fragment, so each tear below is the only one.
    let mut bytes = std::fs::read(&whole).map_err(|err| err.to_string())?;
    let ends = Working::open(&whole)?
        .tracks()
        .iter()
        .filter_map(|track| track.samples.last())
        .map(|sample| sample.at + u64::from(sample.length))
        .max()
        .ok_or("samples to tear")?;
    bytes.truncate(ends as usize);
    std::fs::write(&whole, &bytes).map_err(|err| err.to_string())?;
    let found = Working::open(&whole)?;
    let all = pictures(&found)?.samples.clone();
    let sound: Vec<Sample> = found
        .tracks()
        .iter()
        .find(|track| track.kind == Kind::Sound)
        .map(|track| track.samples.clone())
        .unwrap_or_default();
    let walk = Walk::of(&whole)?;
    let indexes: Vec<(u64, u64)> = walk
        .boxes
        .iter()
        .filter(|found| found.depth == 0 && found.kind == "moof")
        .map(|found| (found.at, found.length))
        .collect();
    let (&(last_index, last_length), &(middle_index, _)) = indexes
        .last()
        .zip(indexes.get(indexes.len() / 2))
        .ok_or("fragments to tear")?;
    let first_of_last = all
        .iter()
        .find(|sample| sample.at > last_index)
        .ok_or("a picture in the last fragment")?;
    let sound_of_last = sound
        .iter()
        .find(|sample| sample.at > last_index)
        .ok_or("sound in the last fragment")?;
    let in_the_middle = all
        .iter()
        .find(|sample| sample.at > middle_index)
        .ok_or("a picture in the middle")?;
    let end = bytes.len() as u64;
    let last = all.last().ok_or("a last picture")?;

    // Each: its name, where the first lost byte is, and the file.
    let zeros = |from: u64, to: u64| {
        let mut torn = bytes.clone();
        torn[from as usize..to as usize].fill(0);
        torn
    };
    let cases: Vec<(&str, u64, Vec<u8>)> = vec![
        ("a megabyte of zeros after its end", end, {
            let mut torn = bytes.clone();
            torn.resize(bytes.len() + (1 << 20), 0);
            torn
        }),
        (
            "cut in the middle of the last fragment's index",
            last_index,
            bytes[..(last_index + last_length / 2) as usize].to_vec(),
        ),
        (
            "cut in the middle of the last fragment's first picture",
            last_index,
            bytes[..(first_of_last.at + u64::from(first_of_last.length) / 2) as usize].to_vec(),
        ),
        (
            "zeros from the middle of the last fragment's first picture to the end",
            first_of_last.at,
            zeros(first_of_last.at + u64::from(first_of_last.length) / 2, end),
        ),
        (
            "zeros from the middle of the last fragment's first piece of sound to the end",
            sound_of_last.at,
            zeros(sound_of_last.at + u64::from(sound_of_last.length) / 2, end),
        ),
        (
            // The picture itself still reads as one; the sound after it is what gives it away.
            "zeros from the last byte of the last picture to the end",
            last.at,
            zeros(last.at + u64::from(last.length) - 1, end),
        ),
        (
            "a hole of 4096 zeros in the middle of the file, from the middle of a picture",
            in_the_middle.at,
            zeros(
                in_the_middle.at + u64::from(in_the_middle.length) / 2,
                in_the_middle.at + u64::from(in_the_middle.length) / 2 + 4096,
            ),
        ),
        (
            "a hole of 64 zeros over the index of a fragment in the middle",
            middle_index,
            zeros(middle_index, middle_index + 64),
        ),
    ];
    for (n, (name, lost_from, file)) in cases.into_iter().enumerate() {
        println!("--- {name}");
        tear(
            asked,
            media,
            tally,
            &format!("torn-{n}"),
            &file,
            lost_from,
            &all,
        )?;
    }

    // A power cut just after Stop: the writer closed the file, and Windows had not yet put all
    // of it on the disk. The file ends in the writer's own last box and every box in it is
    // whole, so only the proving can find the hole.
    println!("--- a file the writer closed, with a hole of zeros in its middle, from the middle of a picture");
    let closed = asked.folder.join("torn-closed-whole.part.mp4");
    write(
        &Wanted {
            seconds: 12,
            container: WORKING,
            ..Wanted::plain(closed.clone(), (1920, 1080))
        },
        tally,
    )?;
    let mut bytes = std::fs::read(&closed).map_err(|err| err.to_string())?;
    let all = pictures(&Working::open(&closed)?)?.samples.clone();
    let middle = all.get(all.len() / 2).ok_or("a picture in the middle")?;
    // The hole stays inside the fragment's samples, where no box begins.
    let walk = Walk::of(&closed)?;
    let samples_end = walk
        .boxes
        .iter()
        .find(|found| {
            found.depth == 0
                && found.kind == "mdat"
                && (found.at..found.at + found.length).contains(&middle.at)
        })
        .map(|found| found.at + found.length)
        .ok_or("the fragment of the picture in the middle")?;
    let from = middle.at + u64::from(middle.length) / 2;
    let to = (from + 4096).min(samples_end);
    bytes[from as usize..to as usize].fill(0);
    let recovered = tear(asked, media, tally, "torn-closed", &bytes, middle.at, &all)?;
    tally.check(
        recovered.closed,
        &format!(
            "with a hole of {} zeros in it, that file still ends in the writer's own last box, every box in it whole",
            to - from
        ),
    );
    Ok(())
}

/// A torn file recovered as at the next start, and held against what lay before its first
/// lost byte. `all` is every picture of the file before it was torn.
fn tear(
    asked: &Asked,
    media: &Media,
    tally: &mut Tally,
    name: &str,
    file: &[u8],
    lost_from: u64,
    all: &[Sample],
) -> Result<Working, String> {
    let working = asked.folder.join(format!("{name}.part.mp4"));
    let kept = asked.folder.join(format!("{name}.mp4"));
    File::create(&working)
        .and_then(|mut made| made.write_all(file))
        .map_err(|err| err.to_string())?;
    // Every picture that lies wholly before the first lost byte.
    let before = all
        .iter()
        .take_while(|sample| sample.at + u64::from(sample.length) <= lost_from)
        .count();
    let recovered = recover(asked, &working, &kept, false, tally)?;
    let have = pictures(&recovered)?.samples.len();
    tally.check(
        have <= before && have + 2 >= before,
        &format!(
            "what lies before the first lost byte is kept, and nothing after it: {have} pictures, where {before} lie before it and the last two may be let go"
        ),
    );
    println!(
        "Windows' reader on the torn file: {}",
        windows_on(media, &working, pictures(&recovered)?)
    );
    hold(&kept, None, false, true, tally)?;
    Ok(recovered)
}
