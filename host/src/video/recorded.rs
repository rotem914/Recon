//! A recording as a document (the plan's 3.7; step S5.9 (a), the store's side).
//!
//! A recording has a document's folder, under a document's number, from the moment its area
//! is chosen. The recorder writes its working file there and keeps `recording.mp4` there
//! (3.6): streamed, never held whole in memory, and never moved once it is kept. Only then
//! does the folder get its `thumb.png` and, last, its `document.json` of the kind
//! `recording`. So a folder with a record always has its file; and a folder with a file and
//! no record is a recording that was being made when Recon ended, which the next start
//! proves, keeps and lists, marked as recovered (C8).
//!
//! A recording is not among the picture documents (`editor.rs`, `Managed`). It has no
//! preserved picture and no notes, and nothing that composes, copies or annotates a picture
//! can reach it. It stands in a list of its own beside them and beside the opened files, and
//! the timeline, the trash and the storage figure take it through the doors they have.
//!
//! The index of its pictures is the file's own, read when it is asked for (`still.rs`). No
//! second copy of it is kept that could come to disagree with the file.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use super::engine::{engine, recover, Ended, Faults, Outcome, Ready, Recovered, Refused, Wanted};
use super::engine::{KEPT, UNFINISHED, WORKING};
use super::listen::Sounds;
use super::media::Media;
use super::still::{still, Index};
use crate::capture::coords::DesktopRect;
use crate::store::{self, Record, SourceRecord};

/// The first picture is the one a recording is known by on the timeline: what a player
/// shows before it is played.
const THUMB_OF: usize = 0;

/// A recording as the list holds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Recorded {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    /// How long it runs, by the file's own index of its pictures.
    pub seconds: f64,
    pub pictures: u32,
    /// Kept by a later start, the Recon that was making it having ended (C8).
    pub recovered: bool,
    pub created_ms: u64,
    pub modified_ms: u64,
    pub file: PathBuf,
    /// The trim (S5.13): where the kept part begins and ends, in seconds, each at a
    /// picture's own edge. None while the whole of it is kept. The file is never cut.
    pub trim: Option<(f64, f64)>,
}

impl Recorded {
    /// How long what leaves it runs: the kept part, or all of it.
    pub fn kept_seconds(&self) -> f64 {
        self.trim.map_or(self.seconds, |(from, to)| to - from)
    }

    fn of(record: &Record, file: PathBuf) -> Option<Recorded> {
        let SourceRecord::Recording {
            seconds,
            pictures,
            recovered,
            trim,
        } = record.source
        else {
            return None;
        };
        Some(Recorded {
            id: record.id,
            width: record.width,
            height: record.height,
            seconds,
            pictures,
            recovered,
            created_ms: record.created_ms,
            modified_ms: record.modified_ms,
            file,
            trim,
        })
    }
}

static LIST: Mutex<Vec<Recorded>> = Mutex::new(Vec::new());

/// The recording that is being made: its number and its folder.
static MAKING: Mutex<Option<(u64, PathBuf)>> = Mutex::new(None);

pub fn all() -> Vec<Recorded> {
    LIST.lock().map(|list| list.clone()).unwrap_or_default()
}

pub fn get(id: u64) -> Option<Recorded> {
    LIST.lock().ok()?.iter().find(|r| r.id == id).cloned()
}

/// A recording's record read from the disk joins the list. Says whether it did: one that
/// is there already, or a record of another kind, does not.
pub fn add(record: Record, file: PathBuf) -> bool {
    let Some(recorded) = Recorded::of(&record, file) else {
        return false;
    };
    let Ok(mut list) = LIST.lock() else {
        return false;
    };
    if list.iter().any(|r| r.id == recorded.id) {
        return false;
    }
    list.push(recorded);
    true
}

/// Empties the list: for a check that points the store somewhere else.
pub fn clear() {
    if let Ok(mut list) = LIST.lock() {
        list.clear();
    }
}

/// Deleted: off the list, its folder into Recon's trash whole, as a picture's goes. A move
/// that fails leaves it listed, and is the caller's to show.
pub fn delete(id: u64) -> Result<(), String> {
    let was = {
        let mut list = LIST.lock().map_err(|_| "the recordings are poisoned")?;
        let at = list
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| format!("recording {id} is not in the list"))?;
        list.remove(at)
    };
    match store::trash(id) {
        Ok(to) => {
            crate::log(&match to {
                Some(to) => format!("recording {id} deleted, into the trash at {}", to.display()),
                None => format!("recording {id} deleted; it had no folder"),
            });
            Ok(())
        }
        Err(err) => {
            crate::log(&format!("recording {id} NOT deleted: {err}"));
            if let Ok(mut list) = LIST.lock() {
                list.push(was);
            }
            Err(format!("not deleted: {err}"))
        }
    }
}

// ---------------------------------------------------------------- one thread that reads them

type Job = Box<dyn FnOnce(&Media) + Send>;

/// A thread that reads recordings back, and the jobs it is handed. Windows' media parts stay
/// on the thread that started them, and a thread that has read a file through them never
/// leaves them (3.2), so it is one thread for as long as the process lives, whoever asks.
struct Worker {
    name: &'static str,
    jobs: OnceLock<Mutex<Sender<Job>>>,
    /// Why Windows' media parts could not be started on it, when they could not.
    unavailable: OnceLock<String>,
}

impl Worker {
    const fn new(name: &'static str) -> Worker {
        Worker {
            name,
            jobs: OnceLock::new(),
            unavailable: OnceLock::new(),
        }
    }

    fn run<T: Send + 'static>(
        &'static self,
        job: impl FnOnce(&Media) -> T + Send + 'static,
    ) -> Result<T, String> {
        let jobs = self.jobs.get_or_init(|| {
            let (jobs, asked) = channel::<Job>();
            let started = std::thread::Builder::new()
                .name(self.name.to_string())
                .spawn(move || match Media::start() {
                    Ok(media) => {
                        let media: &'static Media = Box::leak(Box::new(media));
                        for job in asked {
                            job(media);
                        }
                    }
                    Err(why) => {
                        let _ = self.unavailable.set(why.to_string());
                        // Each job is let go unanswered, which its asker reads as this reason.
                        for job in asked {
                            drop(job);
                        }
                    }
                });
            if let Err(err) = started {
                let _ = self
                    .unavailable
                    .set(format!("the thread that reads recordings: {err}"));
            }
            Mutex::new(jobs)
        });
        let (reply, answer) = channel();
        let gone = || {
            self.unavailable
                .get()
                .cloned()
                .unwrap_or_else(|| "the thread that reads recordings has ended".to_string())
        };
        jobs.lock()
            .map_err(|_| gone())?
            .send(Box::new(move |media| {
                let _ = reply.send(job(media));
            }))
            .map_err(|_| gone())?;
        answer.recv().map_err(|_| gone())
    }
}

/// The one thread that reads recordings back: a thumbnail, a still, a kept file adopted.
static READS: Worker = Worker::new("recon-recorded");

/// The exact cut has a thread of its own (S5.13): it can take minutes, and a recording that
/// ends meanwhile, a thumbnail or "annotate this frame" must not wait behind it.
static CUTS: Worker = Worker::new("recon-recorded-cut");

fn with_media<T: Send + 'static>(
    job: impl FnOnce(&Media) -> T + Send + 'static,
) -> Result<T, String> {
    READS.run(job)
}

// ---------------------------------------------------------------- made, kept, a document

/// A recording made ready in a folder of its own, under a new document's number.
pub fn prepare(
    rect: DesktopRect,
    pointer: bool,
    sounds: Sounds,
    faults: Faults,
) -> Result<(u64, Ready), Refused> {
    let other = |err: String| Refused::Other(err);
    let id = crate::editor::issue_document_id();
    let dir = store::folder(id).map_err(other)?;
    std::fs::create_dir_all(&dir)
        .map_err(|err| other(format!("{} could not be created: {err}", dir.display())))?;
    match engine().prepare(Wanted {
        rect,
        folder: dir.clone(),
        pointer,
        sounds,
        faults,
    }) {
        Ok(ready) => {
            if let Ok(mut making) = MAKING.lock() {
                *making = Some((id, dir));
            }
            // A recording that is playing in the window is paused: a new one is being made.
            crate::editor::announce_recording_began();
            Ok((id, ready))
        }
        Err(refused) => {
            // Nothing was made in it: the folder goes, if it is as empty as it was made.
            let _ = std::fs::remove_dir(&dir);
            Err(refused)
        }
    }
}

/// A selection given up before the release: what was made ready is let go, and its folder
/// with it.
pub fn cancel() -> Result<(), String> {
    engine().cancel()?;
    if let Some((_, dir)) = MAKING.lock().ok().and_then(|mut making| making.take()) {
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}

/// What became of the recording that was being made.
pub struct Finished {
    pub id: u64,
    pub ended: Ended,
    /// The document made of it; none when nothing was kept, or when the working file is left
    /// for the next start.
    pub document: Result<Option<Recorded>, String>,
}

/// Waits for the recording that was being made to end, and makes a document of what the
/// recorder kept. None when no end came in that time. `keep` is asked once the end has
/// come: where it says no, the recording was thrown away (C7), and nothing of it is left,
/// for good.
pub fn finish(wait: Duration, keep: impl Fn() -> bool) -> Option<Finished> {
    // Only a recording made ready here has an end to wait for here: the recorder's ends
    // are handed out once, and one taken for nobody would be lost.
    let (id, dir) = MAKING.lock().ok().and_then(|making| making.clone())?;
    let ended = engine().next_end(wait)?;
    if let Ok(mut making) = MAKING.lock() {
        *making = None;
    }
    let document = match &ended.outcome {
        _ if !keep() => {
            // Thrown away: the working file, the kept one and their folder, which is this
            // recording's alone and was never a document.
            for name in [
                WORKING,
                UNFINISHED,
                KEPT,
                "recording.cut",
                super::saver::NOTE,
            ] {
                let _ = std::fs::remove_file(dir.join(name));
            }
            let _ = std::fs::remove_dir(&dir);
            Ok(None)
        }
        Outcome::Kept { .. } => {
            let folder = dir.clone();
            with_media(move |media| adopt(media, id, &folder, false))
                .and_then(|made| made)
                .map(Some)
        }
        // Left as it is: the next start proves it, keeps it and lists it.
        Outcome::Left { .. } => Ok(None),
        Outcome::Nothing => {
            let _ = std::fs::remove_dir(&dir);
            Ok(None)
        }
    };
    match &document {
        Ok(Some(recorded)) => {
            crate::log(&format!(
                "recording {id} is a document: {} by {}, {:.2} s in {} pictures",
                recorded.width, recorded.height, recorded.seconds, recorded.pictures
            ));
            crate::editor::announce_recording(id);
        }
        Ok(None) => crate::log(&format!("recording {id} left no document: {}", ended.why)),
        Err(err) => crate::log(&format!("recording {id} NOT made a document: {err}")),
    }
    Some(Finished {
        id,
        ended,
        document,
    })
}

/// A kept file made a document: its length and size read from the file's own index, its
/// thumbnail from its first picture, and its record written last, so a folder with a record
/// always has the rest.
fn adopt(media: &Media, id: u64, dir: &Path, recovered: bool) -> Result<Recorded, String> {
    let file = dir.join(KEPT);
    let index = Index::of(&file)?;
    let thumb = thumbnail_from(media, id, &file, &index)?;
    store::write_beside(&dir.join("thumb.png"), &thumb)?;
    let record = Record {
        schema: store::SCHEMA,
        // A document's number is the moment it was made (S1.8).
        id,
        created_ms: id,
        modified_ms: store::millis(SystemTime::now()),
        width: index.width,
        height: index.height,
        source: SourceRecord::Recording {
            seconds: index.length,
            pictures: index.len() as u32,
            recovered,
            trim: None,
        },
        notes: serde_json::Value::Null,
        lasso: Vec::new(),
    };
    // Beside the recording, never into a folder made for it (review 4, T3): a folder that
    // went meanwhile must not come back holding a record and no recording.
    let text = serde_json::to_vec_pretty(&record).map_err(|err| err.to_string())?;
    store::write_beside(&dir.join("document.json"), &text)?;
    let recorded = Recorded::of(&record, file).ok_or("a recording's record is of another kind")?;
    if let Ok(mut list) = LIST.lock() {
        list.retain(|r| r.id != id);
        list.push(recorded.clone());
    }
    Ok(recorded)
}

/// The thumbnail of a recording: one of its own pictures, decoded from the file, at the size
/// the timeline keeps thumbnails at.
fn thumbnail_from(media: &Media, id: u64, file: &Path, index: &Index) -> Result<Vec<u8>, String> {
    let picture = still(media, file, index, THUMB_OF)?;
    crate::editor::thumbnail_of(id, &picture.rgba, picture.width, picture.height)
}

/// The timeline's thumbnail of a recording. It is written when the recording is kept; where
/// it is missing all the same, one picture is decoded from the recording and it is written
/// again. Never from a `source.png`: a recording has none.
pub fn thumbnail(id: u64) -> Result<Vec<u8>, String> {
    let recorded = get(id).ok_or_else(|| format!("recording {id} is not in the list"))?;
    let kept = recorded.file.with_file_name("thumb.png");
    if let Ok(png) = std::fs::read(&kept) {
        return Ok(png);
    }
    let file = recorded.file.clone();
    let png = with_media(move |media| {
        let index = Index::of(&file)?;
        thumbnail_from(media, id, &file, &index)
    })
    .and_then(|made| made)?;
    if let Err(err) = store::write_beside(&kept, &png) {
        crate::log(&format!("recording {id}: thumbnail not kept: {err}"));
    }
    Ok(png)
}

// ---------------------------------------------------------------- played

/// The index of a recording's pictures, read out of the file once and kept for as long as
/// the same file is asked about: its number and its file's version, then the index.
static INDEX: Mutex<Option<(String, std::sync::Arc<Index>)>> = Mutex::new(None);

/// The address the page plays a recording from, which names its number and its file's
/// version (`serve.rs`). Only the host hands one out.
pub fn address(id: u64) -> Result<String, String> {
    let recorded = get(id).ok_or_else(|| format!("recording {id} is not in the list"))?;
    super::serve::address(id, &recorded.file)
}

/// Where a number's recording is, for the address the page plays it from.
pub fn file_of(id: u64) -> Option<PathBuf> {
    get(id).map(|recorded| recorded.file)
}

fn index_of(id: u64) -> Result<(PathBuf, std::sync::Arc<Index>), String> {
    let recorded = get(id).ok_or_else(|| format!("recording {id} is not in the list"))?;
    let version = super::serve::address(id, &recorded.file)?;
    if let Ok(kept) = INDEX.lock() {
        if let Some((of, index)) = kept.as_ref() {
            if *of == version {
                return Ok((recorded.file, index.clone()));
            }
        }
    }
    let index = std::sync::Arc::new(Index::of(&recorded.file)?);
    if let Ok(mut kept) = INDEX.lock() {
        *kept = Some((version, index.clone()));
    }
    Ok((recorded.file, index))
}

/// One picture of a recording, at its own size and in its own colours, with which picture
/// of the file it is.
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub picture: usize,
}

/// Which picture a moment names. The player's own word for the picture it shows is when
/// that picture begins, so the nearest beginning is it (S5.5). A place the player stands at
/// lies inside its picture, so it is the last one that has begun.
fn picture_of(index: &Index, seconds: f64, own: bool) -> usize {
    if own {
        index.nearest(seconds).0
    } else {
        index.showing(seconds)
    }
}

/// The picture a recording shows at the moment its player gave, in seconds: "annotate this
/// frame" (the plan's 3.8). The file's own index says which picture that is.
pub fn frame(id: u64, seconds: f64, own: bool) -> Result<Frame, String> {
    let (file, index) = index_of(id)?;
    let picture = picture_of(&index, seconds, own);
    if let Ok(mut last) = LAST_FRAME.lock() {
        *last = Some((id, picture));
    }
    with_media(move |media| {
        still(media, &file, &index, picture).map(|still| Frame {
            width: still.width,
            height: still.height,
            rgba: still.rgba,
            picture,
        })
    })
    .and_then(|made| made)
}

/// The recording and the picture the last "annotate this frame" took, for the checks.
static LAST_FRAME: Mutex<Option<(u64, usize)>> = Mutex::new(None);

pub fn last_frame() -> Option<(u64, usize)> {
    LAST_FRAME.lock().ok().and_then(|last| *last)
}

/// Which picture of a recording the player's moment names, for the checks.
pub fn picture_at(id: u64, seconds: f64, own: bool) -> Result<usize, String> {
    let (_, index) = index_of(id)?;
    Ok(picture_of(&index, seconds, own))
}

/// Where a step of so many pictures from the one the player shows lands: that picture's own
/// time and a millisecond, which is what makes a player show it (S5.5). None at an end.
pub fn step(id: u64, seconds: f64, own: bool, by: i32) -> Result<Option<f64>, String> {
    let (_, index) = index_of(id)?;
    let picture = picture_of(&index, seconds, own);
    let to = picture as i64 + i64::from(by);
    if to < 0 || to >= index.len() as i64 {
        return Ok(None);
    }
    Ok(Some(index.seconds(to as usize) + 0.001))
}

// ---------------------------------------------------------------- trimmed

/// A recording trimmed (the plan's 3.9; S5.13): the two handles, given in seconds, are put
/// at pictures' own edges and kept in its record. `None`, or handles at its two ends, takes
/// the trim away. The recording's file is not touched, so its address stays what it was.
pub fn trim(id: u64, wanted: Option<(f64, f64)>) -> Result<Recorded, String> {
    let (file, index) = index_of(id)?;
    let trim = match wanted {
        Some((from, to)) if !from.is_finite() || !to.is_finite() => {
            return Err("a trim is two moments of the recording".to_string())
        }
        Some((from, to)) => {
            let (first, last) = index.kept(from, to);
            (first > 0 || last + 1 < index.len()).then(|| index.span(first, last))
        }
        None => None,
    };
    let dir = file.parent().ok_or("the recording has no folder")?;
    let mut record = store::read_record(dir)?;
    let SourceRecord::Recording { trim: kept, .. } = &mut record.source else {
        return Err("that document is not a recording".to_string());
    };
    *kept = trim;
    record.modified_ms = store::millis(SystemTime::now());
    let text = serde_json::to_vec_pretty(&record).map_err(|err| err.to_string())?;
    store::write_beside(&dir.join("document.json"), &text)?;
    let mut list = LIST.lock().map_err(|_| "the recordings are poisoned")?;
    let recorded = list
        .iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| format!("recording {id} is not in the list"))?;
    recorded.trim = trim;
    recorded.modified_ms = record.modified_ms;
    crate::log(&match trim {
        Some((from, to)) => format!("recording {id} trimmed: {from:.6} s to {to:.6} s is kept"),
        None => format!("recording {id}: the whole of it is kept again"),
    });
    Ok(recorded.clone())
}

/// A recording written to `into` as it leaves (S5.12, S5.13): its file copied whole, or
/// with a trim the exact cut, decoded and encoded fresh, so nothing outside the handles
/// goes out. `into` is made new and never written over. `tell` hears how far a cut is, in
/// hundredths. The bytes written.
pub fn write_out(
    recorded: &Recorded,
    into: &Path,
    tell: impl Fn(u32) + Send + 'static,
) -> Result<u64, String> {
    let Some((from, to)) = recorded.trim else {
        return super::outbox::copy_new(&recorded.file, into);
    };
    let id = recorded.id;
    let (file, index) = index_of(id)?;
    let (first, last) = index.kept(from, to);
    let into = into.to_path_buf();
    let said = std::sync::atomic::AtomicU32::new(u32::MAX);
    let written = CUTS
        .run(move |media| {
            super::cut::write(media, &file, &index, first, last, &into, &|done, of| {
                let part = done * 100 / of.max(1);
                if said.swap(part, std::sync::atomic::Ordering::Relaxed) != part {
                    tell(part);
                }
            })
        })
        .and_then(|written| written)?;
    crate::log(&format!(
        "recording {id} cut: pictures {first} to {last}, {:.3} s in {} bytes, by {}, in {} ms",
        written.seconds,
        written.bytes,
        written.encoder,
        written.took.as_millis()
    ));
    Ok(written.bytes)
}

/// A smaller copy of a recording as it leaves, its kept part where it is trimmed, written
/// so that it is `limit` bytes at the most (S5.14; `smaller.rs`). Every file it writes is
/// made by `scratch`, and only the copy is left. `tell` hears how far it is, in hundredths.
pub fn write_smaller(
    recorded: &Recorded,
    limit: u64,
    scratch: impl Fn() -> Result<PathBuf, String> + Send + 'static,
    tell: impl Fn(u32) + Send + 'static,
) -> Result<super::smaller::Fitted, super::smaller::No> {
    use super::smaller::{self, No};
    let id = recorded.id;
    let (file, index) = index_of(id).map_err(No::Failed)?;
    let (first, last) = match recorded.trim {
        Some((from, to)) => index.kept(from, to),
        None => (0, index.len() - 1),
    };
    let bytes = std::fs::metadata(&file)
        .map_err(|err| No::Failed(format!("{}: {err}", file.display())))?
        .len();
    let rest = smaller::rest(bytes, &index, first, last);
    let said = std::sync::atomic::AtomicU32::new(u32::MAX);
    let fitted = CUTS
        .run(move |media| {
            smaller::fit(
                media,
                &file,
                &index,
                first,
                last,
                rest,
                limit,
                &scratch,
                &|part| {
                    if said.swap(part, std::sync::atomic::Ordering::Relaxed) != part {
                        tell(part);
                    }
                },
            )
        })
        .map_err(No::Failed)
        .and_then(|fitted| fitted);
    crate::log(&match &fitted {
        Ok(fitted) => format!(
            "recording {id} made smaller: pictures {first} to {last} in {} bytes for a limit of {limit}, at steps {}, in {} passes",
            fitted.bytes, fitted.steps, fitted.passes
        ),
        Err(no) => format!("recording {id} NOT made smaller for a limit of {limit}: {no}"),
    });
    fitted
}

/// For the checks: what a file of made pictures holds, read back: how many pictures, how
/// long it runs, and the numbers its first and its last picture say.
#[cfg(feature = "stage0-checks")]
pub fn numbers(file: &Path) -> Result<(usize, f64, Option<u32>, Option<u32>), String> {
    let file = file.to_path_buf();
    with_media(move |media| {
        let index = Index::of(&file)?;
        let truth =
            super::judge::Truth::of((index.width, index.height), (index.width, index.height))
                .ok_or("the picture is too small to hold a number")?;
        let says = |n: usize| -> Result<Option<u32>, String> {
            Ok(truth.number(&super::still::held(media, &file, &index, n)?.0))
        };
        Ok((index.len(), index.length, says(0)?, says(index.len() - 1)?))
    })
    .and_then(|read| read)
}

/// For the checks: a recording of made pictures, so many seconds long, written through the
/// way a recording goes and kept as a document, the screen not recorded. `recovered` keeps
/// it as a later start keeps one that was left unfinished, and announces it so. `noisy`
/// gives every picture a band of noise, so that the recording has weight to lose.
#[cfg(feature = "stage0-checks")]
pub fn made(recovered: bool, seconds: u32, noisy: bool) -> Result<Recorded, String> {
    let id = crate::editor::issue_document_id();
    let dir = store::folder(id)?;
    std::fs::create_dir_all(&dir)
        .map_err(|err| format!("{} could not be created: {err}", dir.display()))?;
    let folder = dir.clone();
    let recorded = with_media(move |media| {
        let mut tally = super::judge::Tally::default();
        let mut wanted = super::check::Wanted::plain(folder.join(KEPT), (480, 270));
        wanted.seconds = seconds.max(1);
        wanted.noisy = noisy;
        super::check::write(&wanted, &mut tally)?;
        adopt(media, id, &folder, recovered)
    })
    .and_then(|made| made)?;
    if recovered {
        crate::editor::announce_recovered(id);
    } else {
        crate::editor::announce_recording(id);
    }
    Ok(recorded)
}

// ---------------------------------------------------------------- the next start

/// Whether the start is still looking at recordings left unfinished.
static RECOVERING: Mutex<bool> = Mutex::new(false);

/// At the start: every folder that holds a recording and no record is proved, kept and made
/// a document, marked as recovered, on a thread of its own once the list is whole. The
/// folders were noted by the startup read itself, so the store is not walked again.
pub fn recover_at_start() {
    if let Ok(mut recovering) = RECOVERING.lock() {
        *recovering = true;
    }
    let spawned = std::thread::Builder::new()
        .name("recon-recorded-start".to_string())
        .spawn(|| {
            struct Done;
            impl Drop for Done {
                fn drop(&mut self) {
                    if let Ok(mut recovering) = RECOVERING.lock() {
                        *recovering = false;
                    }
                }
            }
            let _done = Done;
            crate::editor::wait_store_loaded();
            for id in store::take_unfinished() {
                match recover_one(id) {
                    Ok(Some(recorded)) => {
                        crate::log(&format!(
                            "recording {id} recovered: {:.2} s in {} pictures",
                            recorded.seconds, recorded.pictures
                        ));
                        crate::editor::announce_recovered(id);
                    }
                    Ok(None) => crate::log(&format!("recording {id}: nothing of it could be kept")),
                    Err(err) => crate::log(&format!("recording {id} NOT recovered: {err}")),
                }
            }
        });
    if spawned.is_err() {
        if let Ok(mut recovering) = RECOVERING.lock() {
            *recovering = false;
        }
    }
}

/// Whether the start is still looking at recordings left unfinished.
pub fn recovering() -> bool {
    RECOVERING
        .lock()
        .map(|recovering| *recovering)
        .unwrap_or(false)
}

/// One folder with a recording and no record. A working file is proved and kept as far as
/// it stands (`engine::recover`); a kept file is taken as it is. One that somebody still
/// holds is left alone.
fn recover_one(id: u64) -> Result<Option<Recorded>, String> {
    let dir = store::folder(id)?;
    if dir.join("document.json").exists() {
        return Ok(None);
    }
    if recover(&dir)? == Recovered::InUse {
        return Err("it is still being written by another Recon".to_string());
    }
    if !dir.join(KEPT).is_file() {
        // Nothing whole was in it. The folder goes if nothing at all is left in it, and
        // stays, with whatever it holds, if anything is.
        let empty = [WORKING, UNFINISHED]
            .iter()
            .all(|name| !dir.join(name).exists());
        if empty {
            let _ = std::fs::remove_dir(&dir);
        }
        return Ok(None);
    }
    let folder = dir.clone();
    with_media(move |media| adopt(media, id, &folder, true))
        .and_then(|made| made)
        .map(Some)
}
