//! The document store (S1.8, part 5): one folder per document under the store root, holding
//! the preserved image as `source.png`, written once and never rewritten, and
//! `document.json` with a schema version, rewritten on every save. Every write goes to a
//! temporary file beside its target and is renamed into place (QA §5), so a document on
//! disk is always whole: the old one or the new one, never half of either.
//!
//! The root is set once at startup: the user's local application data in the product,
//! since documents are large and machine-local, and a folder beside the executable for the
//! checks, so a check never writes into the user's own documents. There is no index; the
//! folders are the index, and a scan reads every `document.json` it can parse.
//!
//! A screen recording is a document of a kind of its own (the recording plan's 3.7, S5.9):
//! its folder holds `recording.mp4` where a picture's holds `source.png`, written there by
//! the recorder as it runs and never taken whole into memory. Its folder has no
//! `document.json` until the file is kept, so a folder with a record always has its file.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCHEMA: u32 = 1;

static ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Where the product keeps its documents: `%LOCALAPPDATA%\Recon\documents`.
pub fn product_root() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Recon").join("documents"))
}

pub fn set_root(path: PathBuf) {
    if let Ok(mut slot) = ROOT.lock() {
        *slot = Some(path);
    }
    if let Ok(mut sizes) = SIZES.lock() {
        sizes.clear();
    }
}

/// The size ledger (S2.8): each document folder's bytes on disk, by number, kept in memory
/// so the storage figure never walks the store. Filled as the folders are read at startup,
/// and corrected by the one write, move or removal that changed a folder, each of which
/// reads that folder alone. A walk of thirty thousand folders on every timeline refresh is
/// what this replaces.
static SIZES: Mutex<std::collections::BTreeMap<u64, u64>> =
    Mutex::new(std::collections::BTreeMap::new());

/// Measures one document folder into the ledger: the sum of its files when it holds a
/// `document.json`, else gone from the ledger. A folder outside the store root, the trash
/// among them, is never entered.
pub fn note_folder(dir: &Path) {
    let Ok(root) = root() else {
        return;
    };
    if dir.parent() != Some(root.as_path()) {
        return;
    }
    let Some(id) = dir
        .file_name()
        .and_then(|n| n.to_string_lossy().parse::<u64>().ok())
    else {
        return;
    };
    let bytes = dir.join("document.json").is_file().then(|| {
        std::fs::read_dir(dir)
            .map(|files| {
                files
                    .flatten()
                    .filter_map(|f| f.metadata().ok())
                    .filter(|m| m.is_file())
                    .map(|m| m.len())
                    .sum::<u64>()
            })
            .unwrap_or(0)
    });
    if let Ok(mut sizes) = SIZES.lock() {
        match bytes {
            Some(bytes) => {
                sizes.insert(id, bytes);
            }
            None => {
                sizes.remove(&id);
            }
        }
    }
}

/// What the store holds, from the ledger: how many documents and their bytes together.
pub fn storage() -> (u32, u64) {
    SIZES
        .lock()
        .map(|sizes| (sizes.len() as u32, sizes.values().sum()))
        .unwrap_or((0, 0))
}

/// Every document folder's number, oldest first, from the folder names alone: one read of
/// the store's root, whatever it holds, and no record opened. A number is a creation time
/// (S1.8), so this order is the order of creation.
pub fn folder_ids() -> Vec<u64> {
    let Ok(root) = root() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut ids: Vec<u64> = entries
        .flatten()
        .filter(|entry| entry.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|entry| entry.file_name().to_string_lossy().parse::<u64>().ok())
        .collect();
    ids.sort_unstable();
    ids
}

/// One document's record and its image's path, the folder measured into the ledger on
/// the way. A folder that does not parse, or has no image, is named on the log and left
/// where it is, never deleted.
pub fn read_one(id: u64) -> Option<(Record, PathBuf)> {
    let dir = folder(id).ok()?;
    note_folder(&dir);
    match read_record(&dir) {
        Ok(record) => {
            let main = dir.join(record.main_file());
            if main.is_file() {
                Some((record, main))
            } else {
                println!(
                    "store: {} has no {}, left alone",
                    dir.display(),
                    record.main_file()
                );
                None
            }
        }
        Err(err) => {
            println!("store: skipped {err}");
            #[cfg(feature = "stage0-checks")]
            note_unfinished(id, &dir);
            None
        }
    }
}

/// The name a recording is kept under in its folder, where a picture has `source.png`.
#[cfg(feature = "stage0-checks")]
pub const RECORDING: &str = "recording.mp4";

/// Folders met at the startup read that hold a recording and no record: one that was being
/// made when Recon ended, or was kept and not yet a document. Taken once the list is whole
/// (`video::recorded`), so the store's folders are never walked a second time for them.
#[cfg(feature = "stage0-checks")]
static UNFINISHED: Mutex<Vec<u64>> = Mutex::new(Vec::new());

#[cfg(feature = "stage0-checks")]
fn note_unfinished(id: u64, dir: &Path) {
    use crate::video::engine::{KEPT, UNFINISHED as HALF_KEPT, WORKING};
    if dir.join("document.json").exists() {
        return;
    }
    if [WORKING, HALF_KEPT, KEPT]
        .iter()
        .any(|name| dir.join(name).is_file())
    {
        if let Ok(mut unfinished) = UNFINISHED.lock() {
            if !unfinished.contains(&id) {
                unfinished.push(id);
            }
        }
    }
}

/// The folders noted so far, each handed over once.
#[cfg(feature = "stage0-checks")]
pub fn take_unfinished() -> Vec<u64> {
    UNFINISHED
        .lock()
        .map(|mut unfinished| std::mem::take(&mut *unfinished))
        .unwrap_or_default()
}

pub fn root() -> Result<PathBuf, String> {
    ROOT.lock()
        .ok()
        .and_then(|slot| slot.clone())
        .ok_or_else(|| "the store has no root".to_string())
}

pub fn folder(id: u64) -> Result<PathBuf, String> {
    Ok(root()?.join(id.to_string()))
}

/// Recon's own trash, beside the documents: a deleted document's folder moves here whole
/// and is swept after thirty days (S2.5, Rotem's call on 2026-09-14). Never the system's
/// recycle bin, whose emptying is not ours to time.
pub fn trash_root() -> Result<PathBuf, String> {
    let root = root()?;
    Ok(root
        .parent()
        .map(|p| p.join("trash"))
        .unwrap_or_else(|| root.join("trash")))
}

/// The timeline's tabs (Rotem, 2026-09-16), beside the documents and the trash: one file the
/// page owns whole, like a document's notes, and the host never reads.
pub fn tabs_path() -> Result<PathBuf, String> {
    let root = root()?;
    Ok(root
        .parent()
        .map(|p| p.join("tabs.json"))
        .unwrap_or_else(|| root.join("tabs.json")))
}

/// Where the list of opened files lives, beside the tabs: pointers only, never pixels.
pub fn opened_path() -> Result<PathBuf, String> {
    let root = root()?;
    Ok(root
        .parent()
        .map(|p| p.join("opened.json"))
        .unwrap_or_else(|| root.join("opened.json")))
}

/// Where Lasso leaves its notes (Rotem, 2026-12-26), beside the documents: `from_lasso.rs`.
pub fn lasso_path() -> Result<PathBuf, String> {
    let root = root()?;
    Ok(root
        .parent()
        .map(|p| p.join("from-lasso"))
        .unwrap_or_else(|| root.join("from-lasso")))
}

pub const TRASH_DAYS: u64 = 30;

/// Moves a document's folder into the trash, whole, with the time it was trashed written
/// beside it. A folder that is not on disk yet is nothing to move.
pub fn trash(id: u64) -> Result<Option<PathBuf>, String> {
    let from = folder(id)?;
    if !from.is_dir() {
        return Ok(None);
    }
    let trash = trash_root()?;
    std::fs::create_dir_all(&trash)
        .map_err(|err| format!("{} could not be created: {err}", trash.display()))?;
    let to = trash.join(id.to_string());
    if to.exists() {
        let _ = std::fs::remove_dir_all(&to);
    }
    rename_retry(&from, &to)
        .map_err(|err| format!("{} could not be moved to the trash: {err}", from.display()))?;
    note_folder(&from);
    let stamp = format!("{}", millis(SystemTime::now()));
    write_atomic(&to.join("trashed"), stamp.as_bytes())?;
    Ok(Some(to))
}

/// Moves a trashed document's folder back among the documents, the stamp removed (S2.7).
pub fn restore(id: u64) -> Result<PathBuf, String> {
    let from = trash_root()?.join(id.to_string());
    if !from.is_dir() {
        return Err(format!("document {id} is not in the trash"));
    }
    let to = folder(id)?;
    if to.exists() {
        return Err(format!("document {id} is already among the documents"));
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("{} could not be created: {err}", parent.display()))?;
    }
    rename_retry(&from, &to)
        .map_err(|err| format!("{} could not be moved back: {err}", from.display()))?;
    let _ = std::fs::remove_file(to.join("trashed"));
    note_folder(&to);
    Ok(to)
}

/// Moves a folder with a second of short retries on a permission error. A file in the
/// folder can be open for a moment, a thumbnail being read or an image being written on
/// its thread, and Windows refuses to move a folder with an open file in it. A folder
/// truly held is still refused, and said so. The trash and the restore both move this way
/// (review 4, T2).
fn rename_retry(from: &Path, to: &Path) -> std::io::Result<()> {
    let started = SystemTime::now();
    let mut moved = std::fs::rename(from, to);
    while let Err(err) = &moved {
        let waited = started.elapsed().unwrap_or_default();
        if err.kind() != std::io::ErrorKind::PermissionDenied
            || waited > std::time::Duration::from_secs(1)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        moved = std::fs::rename(from, to);
    }
    moved
}

/// What the trash holds: each folder's number and how many days it has been there.
pub fn trash_list() -> Vec<(u64, u64)> {
    let Ok(trash) = trash_root() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(&trash) else {
        return Vec::new();
    };
    let now = millis(SystemTime::now());
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let Some(id) = dir
            .file_name()
            .and_then(|n| n.to_string_lossy().parse::<u64>().ok())
        else {
            continue;
        };
        let trashed = std::fs::read_to_string(dir.join("trashed"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .or_else(|| {
                std::fs::metadata(&dir)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .map(millis)
            })
            .unwrap_or(now);
        found.push((id, now.saturating_sub(trashed) / 86_400_000));
    }
    found
}

/// Removes, for good, every trashed document older than the limit. Returns the numbers
/// removed. Run at startup, so a day of use costs nothing here.
pub fn sweep_trash(days: u64) -> Vec<u64> {
    let Ok(trash) = trash_root() else {
        return Vec::new();
    };
    let mut removed = Vec::new();
    for (id, age) in trash_list() {
        if age >= days && std::fs::remove_dir_all(trash.join(id.to_string())).is_ok() {
            removed.push(id);
        }
    }
    removed
}

pub fn millis(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn from_millis(ms: u64) -> SystemTime {
    UNIX_EPOCH + std::time::Duration::from_millis(ms)
}

/// Where a document's image came from, as it is written. `path` is the file's full path as
/// it was opened; `frame` the frame or page that was on screen at Annotate (§3.8).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum SourceRecord {
    Capture,
    File {
        path: String,
        frame: u32,
        modified_ms: Option<u64>,
        len: u64,
    },
    /// A screen recording (the recording plan's 3.7, S5.9). Only a build that has the
    /// recorder knows the kind. Every other, the Recons from before it among them, fails to
    /// read this one record, says so on the log and leaves the folder alone: the safe
    /// outcome, where a `source.png` written to slip past would be shown as a still.
    #[cfg(feature = "stage0-checks")]
    Recording {
        /// How long it runs, in seconds, by the file's own index of its pictures.
        #[serde(default)]
        seconds: f64,
        /// How many pictures it holds.
        #[serde(default)]
        pictures: u32,
        /// It was kept by a later start, the Recon that was making it having ended (C8).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        recovered: bool,
        /// The trim (the recording plan's 3.9; S5.13): where the kept part begins and where
        /// it ends, in seconds of the recording, each at a picture's own edge. Absent until
        /// it is trimmed. The recording's file is never cut, so the two numbers are all of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trim: Option<(f64, f64)>,
    },
}

/// One `document.json`. The notes are the page's own object, carried whole and never
/// interpreted by the host, so the document format is not coupled to anything here.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Record {
    pub schema: u32,
    pub id: u64,
    pub created_ms: u64,
    pub modified_ms: u64,
    pub width: u32,
    pub height: u32,
    pub source: SourceRecord,
    pub notes: serde_json::Value,
    /// The ids of the notes Lasso left that are in this document (Rotem, 2026-12-26): the one
    /// that made it, and any whose words were typed into one of its bubbles. Written in the
    /// same write as the words, so a note is never taken in twice. Absent in a document with
    /// none, and passed over by a Recon from before it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lasso: Vec<String>,
}

impl Record {
    /// The file a document is nothing without: its picture, or its recording.
    pub fn main_file(&self) -> &'static str {
        match self.source {
            #[cfg(feature = "stage0-checks")]
            SourceRecord::Recording { .. } => RECORDING,
            _ => "source.png",
        }
    }
}

/// How many temporary files this process has named, so no two share a name.
static TEMPORARIES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Writes the bytes to a temporary file beside the target, flushes it, and renames it into
/// place, the target's folder made when it is missing.
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    write_into(target, bytes, true)
}

/// The same write, into a folder that is already there and never into one made for it: a
/// document's folder that a delete moved away meanwhile must not come back as a folder
/// holding one file, which blocks its restore for good (review 4, T3). For a thumbnail, or
/// an image encoded after its document was deleted.
pub fn write_beside(target: &Path, bytes: &[u8]) -> Result<(), String> {
    write_into(target, bytes, false)
}

fn write_into(target: &Path, bytes: &[u8], create: bool) -> Result<(), String> {
    let parent = target
        .parent()
        .ok_or_else(|| format!("{} has no folder", target.display()))?;
    if create {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("{} could not be created: {err}", parent.display()))?;
    } else if !parent.is_dir() {
        return Err(format!(
            "{} is not there, so nothing is written beside it",
            parent.display()
        ));
    }
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    // The process id and a counter: two writers of one target in this process, two threads
    // making the same thumbnail, must not share a temporary file (review T8).
    let temporary = parent.join(format!(
        "{name}.{}.{}.tmp",
        std::process::id(),
        TEMPORARIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        // Flushed to the disk before the rename (review T3): without it a power cut can
        // commit the name before the bytes, and the file that survives is empty.
        file.sync_all()
    })();
    if let Err(err) = written {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!(
            "{} could not be written: {err}",
            temporary.display()
        ));
    }
    std::fs::rename(&temporary, target).map_err(|err| {
        let _ = std::fs::remove_file(&temporary);
        format!("{} could not be put in place: {err}", target.display())
    })?;
    note_folder(parent);
    Ok(())
}

/// The preserved image, written once. A second call for the same document changes nothing
/// and returns the existing path: the source is never rewritten.
pub fn write_source(id: u64, png: &[u8]) -> Result<PathBuf, String> {
    let path = folder(id)?.join("source.png");
    if path.is_file() {
        return Ok(path);
    }
    write_atomic(&path, png)?;
    Ok(path)
}

pub fn write_record(record: &Record) -> Result<(), String> {
    let path = folder(record.id)?.join("document.json");
    let text = serde_json::to_vec_pretty(record).map_err(|err| err.to_string())?;
    write_atomic(&path, &text)
}

/// A document written whole, its picture, its thumbnail when it has one and its record at
/// once: into a folder whose name starts with a dot, which no start reads, and that one then
/// renamed to the document's number in one step. So a crash leaves the document or nothing of
/// it (Rotem's notes from Lasso, 2026-12-26: the other copy goes the moment this one is there).
pub fn write_whole(
    record: &Record,
    source: &[u8],
    thumb: Option<&[u8]>,
) -> Result<PathBuf, String> {
    let dir = folder(record.id)?;
    let making = dir.with_file_name(format!(".{}", record.id));
    let text = serde_json::to_vec_pretty(record).map_err(|err| err.to_string())?;
    let written = write_atomic(&making.join("source.png"), source)
        .and_then(|()| match thumb {
            Some(thumb) => write_atomic(&making.join("thumb.png"), thumb),
            None => Ok(()),
        })
        .and_then(|()| write_atomic(&making.join("document.json"), &text))
        .and_then(|()| {
            rename_retry(&making, &dir)
                .map_err(|err| format!("{} could not be put in place: {err}", dir.display()))
        });
    if let Err(err) = written {
        let _ = std::fs::remove_dir_all(&making);
        return Err(err);
    }
    note_folder(&dir);
    Ok(dir)
}

/// Clears what a crash in the middle of `write_whole` left, before the folders are read.
pub fn clear_half_made() {
    let Ok(entries) = root().and_then(|root| std::fs::read_dir(root).map_err(|e| e.to_string()))
    else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let half_made = name
            .strip_prefix('.')
            .is_some_and(|id| id.parse::<u64>().is_ok());
        if half_made && entry.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

pub fn read_record(dir: &Path) -> Result<Record, String> {
    let path = dir.join("document.json");
    let text = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let record: Record =
        serde_json::from_slice(&text).map_err(|err| format!("{}: {err}", path.display()))?;
    if record.schema > SCHEMA {
        return Err(format!(
            "{}: schema {} is newer than this build's {SCHEMA}",
            path.display(),
            record.schema
        ));
    }
    Ok(record)
}

/// Every document on disk that parses, with its image's path, last modified last: what the
/// startup read did whole until S2.8, kept for the tests that measure it.
#[cfg(test)]
pub fn scan() -> Vec<(Record, PathBuf)> {
    let mut found: Vec<(Record, PathBuf)> = folder_ids().into_iter().filter_map(read_one).collect();
    found.sort_by_key(|(record, _)| record.modified_ms);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_is_whole_and_the_source_is_never_rewritten() {
        // Under the crate's own build folder, never the system's temporary one (rule 12).
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        set_root(dir.clone());
        let first = write_source(42, b"first").unwrap();
        let second = write_source(42, b"second").unwrap();
        assert_eq!(first, second);
        assert_eq!(std::fs::read(&first).unwrap(), b"first");
        let record = Record {
            schema: SCHEMA,
            id: 42,
            created_ms: 1,
            modified_ms: 2,
            width: 4,
            height: 3,
            source: SourceRecord::Capture,
            notes: serde_json::json!({ "callouts": [] }),
            lasso: Vec::new(),
        };
        write_record(&record).unwrap();
        let mut again = record.clone();
        again.modified_ms = 3;
        write_record(&again).unwrap();
        let back = read_record(&folder(42).unwrap()).unwrap();
        assert_eq!(back.modified_ms, 3);
        assert!(std::fs::read_dir(folder(42).unwrap())
            .unwrap()
            .flatten()
            .all(|e| !e.path().to_string_lossy().ends_with(".tmp")));
        assert_eq!(scan().len(), 1);
        // A record from before Lasso's notes reads as one with none, and one with none says
        // nothing of them; the ids of one that has some come back in their order.
        assert!(
            !std::fs::read_to_string(folder(42).unwrap().join("document.json"))
                .unwrap()
                .contains("lasso")
        );
        assert!(back.lasso.is_empty());
        again.lasso = vec!["1766789012345-0001".into(), "1766789012399-0001".into()];
        write_record(&again).unwrap();
        assert_eq!(
            read_record(&folder(42).unwrap()).unwrap().lasso,
            again.lasso
        );
        // Beside the files of a folder that is there, the write lands; into a folder that
        // is not, it is refused and no folder appears (review 4, T3).
        write_beside(&folder(42).unwrap().join("thumb.png"), b"thumb").unwrap();
        assert_eq!(
            std::fs::read(folder(42).unwrap().join("thumb.png")).unwrap(),
            b"thumb"
        );
        let gone = folder(43).unwrap();
        assert!(write_beside(&gone.join("thumb.png"), b"thumb").is_err());
        assert!(!gone.exists(), "no folder is made for a write beside");
        // A document written whole is there with all of it, and a half-made one is not: it is
        // passed over by a read and cleared at a start, the whole ones left alone.
        let whole = Record {
            id: 44,
            lasso: vec!["1766789012345-0001".into()],
            ..record.clone()
        };
        let there = write_whole(&whole, b"picture", Some(b"small")).unwrap();
        assert_eq!(there, folder(44).unwrap());
        assert_eq!(read_record(&there).unwrap().lasso, whole.lasso);
        assert_eq!(std::fs::read(there.join("source.png")).unwrap(), b"picture");
        assert_eq!(std::fs::read(there.join("thumb.png")).unwrap(), b"small");
        write_atomic(&dir.join(".45").join("source.png"), b"half").unwrap();
        std::fs::create_dir_all(dir.join(".not-a-number")).unwrap();
        assert_eq!(folder_ids(), [42, 44]);
        clear_half_made();
        assert!(!dir.join(".45").exists());
        assert!(dir.join(".not-a-number").exists());
        assert_eq!(folder_ids(), [42, 44]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// S2.8's measurement, run by hand: what the startup scan costs at a year of
    /// thousands of captures a month. Ignored because it writes sixty thousand files.
    /// `cargo test --features stage0-checks -- --ignored --nocapture thirty_thousand`
    #[test]
    #[ignore]
    fn thirty_thousand_documents_scan_in() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("store-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        set_root(dir.clone());
        let started = std::time::Instant::now();
        for id in 1..=30_000u64 {
            write_source(id, b"not a png, the scan only asks whether it exists").unwrap();
            write_record(&Record {
                schema: SCHEMA,
                id,
                created_ms: id,
                modified_ms: id,
                width: 1920,
                height: 1080,
                source: SourceRecord::Capture,
                notes: serde_json::json!({ "callouts": [{ "id": "c1", "text": "a note of ordinary length" }] }),
                lasso: Vec::new(),
            })
            .unwrap();
        }
        println!("written in {:?}", started.elapsed());
        for pass in 1..=3 {
            let started = std::time::Instant::now();
            let found = scan();
            println!(
                "scan {pass}: {} documents in {:?}",
                found.len(),
                started.elapsed()
            );
            assert_eq!(found.len(), 30_000);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_recording_is_a_kind_of_its_own_and_a_kind_not_known_is_refused_whole() {
        let record = |source: &str| {
            format!(
                r#"{{"schema":1,"id":7,"created_ms":1,"modified_ms":2,"width":4,"height":3,"source":{source},"notes":null}}"#
            )
        };
        // What a Recon from before recordings meets in a recording's folder: a kind it does
        // not know. The record is refused whole, and never read as a picture.
        let refused = serde_json::from_str::<Record>(&record(r#"{"kind":"film"}"#))
            .unwrap_err()
            .to_string();
        assert!(refused.contains("unknown variant"), "{refused}");
        // The kinds from before it read as they did, and are nothing without a picture.
        let capture: Record = serde_json::from_str(&record(r#"{"kind":"capture"}"#)).unwrap();
        assert_eq!(capture.main_file(), "source.png");
        #[cfg(feature = "stage0-checks")]
        {
            assert_eq!(RECORDING, crate::video::engine::KEPT);
            let mut kept = capture.clone();
            kept.source = SourceRecord::Recording {
                seconds: 12.5,
                pictures: 375,
                recovered: false,
                trim: None,
            };
            let text = serde_json::to_string(&kept).unwrap();
            assert!(text.contains(r#""kind":"recording""#), "{text}");
            assert!(!text.contains("recovered"), "{text}");
            // An untrimmed recording's record is as it was before there was a trim.
            assert!(!text.contains("trim"), "{text}");
            let back: Record = serde_json::from_str(&text).unwrap();
            assert_eq!(back.main_file(), RECORDING);
            assert!(matches!(
                back.source,
                SourceRecord::Recording { seconds, pictures: 375, recovered: false, trim: None } if seconds == 12.5
            ));
            // One that a later start kept says so, and one that says nothing but its kind
            // still reads.
            kept.source = SourceRecord::Recording {
                seconds: 1.0,
                pictures: 30,
                recovered: true,
                trim: Some((0.1, 0.9)),
            };
            let text = serde_json::to_string(&kept).unwrap();
            assert!(text.contains(r#""recovered":true"#), "{text}");
            // A trim is two numbers, and reads back as the same two.
            assert!(text.contains(r#""trim":[0.1,0.9]"#), "{text}");
            let back: Record = serde_json::from_str(&text).unwrap();
            assert!(matches!(
                back.source,
                SourceRecord::Recording { trim: Some((from, to)), .. } if from == 0.1 && to == 0.9
            ));
            let bare: Record = serde_json::from_str(&record(r#"{"kind":"recording"}"#)).unwrap();
            assert!(matches!(
                bare.source,
                SourceRecord::Recording {
                    pictures: 0,
                    recovered: false,
                    ..
                }
            ));
        }
    }
}
