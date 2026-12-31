//! The outbox (the plan's 3.9; step S5.12): where a recording that is copied stands as a
//! file a person can read the name of.
//!
//! The clipboard carries only a path, and a pasted file takes that path's last part as its
//! name. So the store's own `documents\12\recording.mp4` never goes on the clipboard: it
//! would show the store's path to whatever is pasted into, and a cut and paste would move it
//! out of the store. Copy writes a plain copy, `Recon 2026-09-21 14.32.mp4`, into
//! `outbox\` beside the documents, and that is the path the clipboard names. A plain copy
//! and not a hard link: a link is the same file to Windows' sharing rules, so an upload in
//! progress could block deleting the document.
//!
//! It is swept by looking at the clipboard itself: a file the clipboard still names stays,
//! and anything else older than some minutes goes. Only Recon's own files are ever here, so
//! rule 11 is untouched.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};

use super::recorded::Recorded;

/// Whether a copied recording may be in Windows' clipboard history and its synced
/// clipboard (C19). The plan's recommendation, kept out, since a client's screen is on it;
/// provisional until Rotem answers.
pub const IN_HISTORY: bool = false;

/// A size as a person reads it.
pub fn size_text(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let size = bytes as f64;
    if size >= 1024.0 * MB {
        format!("{:.2} GB", size / (1024.0 * MB))
    } else if size >= MB {
        format!("{:.1} MB", size / MB)
    } else {
        format!("{:.0} KB", (size / 1024.0).max(1.0))
    }
}

/// How old a copy that the clipboard no longer names has to be before it goes: long enough
/// for a paste that has begun to read it, or an uploader to finish opening it.
const KEPT_FOR: Duration = Duration::from_secs(10 * 60);

/// Beside the documents, under Recon's own folder.
pub fn folder() -> Result<PathBuf, String> {
    let root = crate::store::root()?;
    Ok(root
        .parent()
        .ok_or("the store has no folder above it")?
        .join("outbox"))
}

/// Days since 1970 as a year, a month and a day.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// The name of a copied or saved recording (C18): `Recon`, the day and the minute it was
/// made, by the local clock given as minutes ahead of the world's. Never a window's title,
/// which can carry a client's name into a file he forgot he sent.
pub fn name_at(made_ms: u64, ahead_minutes: i64) -> String {
    let minutes = (made_ms / 60_000) as i64 + ahead_minutes;
    let (year, month, day) = civil(minutes.div_euclid(1440));
    let of_day = minutes.rem_euclid(1440);
    format!(
        "Recon {year:04}-{month:02}-{day:02} {:02}.{:02}.mp4",
        of_day / 60,
        of_day % 60
    )
}

/// How far the local clock is ahead of the world's now, in minutes.
fn ahead_minutes() -> i64 {
    let (local, world) = unsafe { (GetLocalTime(), GetSystemTime()) };
    let minutes = |t: windows::Win32::Foundation::SYSTEMTIME| {
        i64::from(t.wDay) * 1440 + i64::from(t.wHour) * 60 + i64::from(t.wMinute)
    };
    let mut ahead = minutes(local) - minutes(world);
    // Across a month's end the day of the month wraps.
    if ahead > 720 {
        ahead -= 1440 * 28;
        ahead = ahead.rem_euclid(1440) - 1440;
    } else if ahead < -720 {
        ahead = ahead.rem_euclid(1440);
    }
    ahead
}

pub fn name_of(recorded: &Recorded) -> String {
    name_at(recorded.created_ms, ahead_minutes())
}

/// A recording's file written whole to a new path: created new, never over anything, and
/// flushed before it is named done. A write that fails midway leaves no half file.
pub fn copy_new(from: &Path, to: &Path) -> Result<u64, String> {
    let mut source = std::fs::File::open(from)
        .map_err(|err| format!("{} could not be read: {err}", from.display()))?;
    let mut target = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|err| format!("{} could not be created: {err}", to.display()))?;
    match std::io::copy(&mut source, &mut target)
        .and_then(|bytes| target.sync_all().map(|()| bytes))
    {
        Ok(bytes) => Ok(bytes),
        Err(err) => {
            drop(target);
            let _ = std::fs::remove_file(to);
            Err(format!("{} could not be written: {err}", to.display()))
        }
    }
}

/// What the sweep must leave: the files the clipboard names, and the one an upload that is
/// on its way reads from (a trimmed recording goes to Drive from here, S5.13). None when
/// the clipboard cannot be read, which is not a clipboard that names nothing: no sweep then.
fn named() -> Option<Vec<PathBuf>> {
    let mut named = crate::clipboard::files()?.paths;
    named.extend(super::drive::uploading());
    Some(named)
}

/// A readable copy of a recording in the outbox, under a name nothing there has: a second
/// copy in the same minute gets a suffix, since the first may still be open in an uploader.
/// A trimmed recording's copy is the exact cut (S5.13). The path and how many bytes it
/// holds. `tell` hears how far a cut is, in hundredths.
pub fn stage(
    recorded: &Recorded,
    tell: impl Fn(u32) + Send + 'static,
) -> Result<(PathBuf, u64), String> {
    let folder = folder()?;
    std::fs::create_dir_all(&folder)
        .map_err(|err| format!("{} could not be created: {err}", folder.display()))?;
    if let Some(named) = named() {
        sweep(&folder, &named, SystemTime::now());
    }
    let name = name_of(recorded);
    let path = crate::export::available(&folder, &name);
    // Explorer and browsers mishandle a path of 260 characters or more; ten more for the
    // suffix a second copy of the minute takes.
    if std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str()).count() + 10 >= 260 {
        return Err(format!("{} is too long a path to paste", path.display()));
    }
    if recorded.trim.is_none() {
        let bytes = copy_new(&recorded.file, &path)?;
        return Ok((path, bytes));
    }
    // A cut takes a while, and another copy may take the name meanwhile: it is written
    // under a name of this process's own and given the free readable one when it is whole.
    let scratch = scratch()?;
    let bytes = super::recorded::write_out(recorded, &scratch, tell)?;
    let path = crate::export::available(&folder, &name);
    if let Err(err) = std::fs::rename(&scratch, &path) {
        let _ = std::fs::remove_file(&scratch);
        return Err(format!("{} could not be named: {err}", path.display()));
    }
    Ok((path, bytes))
}

/// A copy of a recording in the outbox that is `limit` bytes at the most (the smaller copy,
/// S5.14): the recording itself where it is under that as it stands, and otherwise written
/// again, coarser, as `smaller.rs` says. The path, its bytes, and whether it was made
/// coarser than the recording.
pub fn stage_smaller(
    recorded: &Recorded,
    limit: u64,
    tell: impl Fn(u32) + Send + 'static,
) -> Result<(PathBuf, u64, bool), super::smaller::No> {
    use super::smaller::No;
    let whole = std::fs::metadata(&recorded.file).map_or(u64::MAX, |file| file.len());
    if recorded.trim.is_none() && whole <= limit {
        return stage(recorded, tell)
            .map(|(path, bytes)| (path, bytes, false))
            .map_err(No::Failed);
    }
    let folder = folder().map_err(No::Failed)?;
    std::fs::create_dir_all(&folder)
        .map_err(|err| No::Failed(format!("{} could not be created: {err}", folder.display())))?;
    if let Some(named) = named() {
        sweep(&folder, &named, SystemTime::now());
    }
    // Said before the writing, which takes a while: a path too long to paste, as `stage` has it.
    let name = name_of(recorded);
    let path = crate::export::available(&folder, &name);
    if std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str()).count() + 10 >= 260 {
        return Err(No::Failed(format!(
            "{} is too long a path to paste",
            path.display()
        )));
    }
    let fitted = super::recorded::write_smaller(recorded, limit, scratch, tell)?;
    let path = crate::export::available(&folder, &name);
    if let Err(err) = std::fs::rename(&fitted.file, &path) {
        let _ = std::fs::remove_file(&fitted.file);
        return Err(No::Failed(format!(
            "{} could not be named: {err}",
            path.display()
        )));
    }
    Ok((path, fitted.bytes, fitted.steps != super::path::STEPS))
}

/// How many paths this process has made for a cut on its way somewhere else.
static SCRATCHES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How the name of every file this process is writing a cut through begins. The sweep
/// leaves those alone however old: a cut of a long recording takes minutes.
fn own_cuts() -> String {
    format!("cut {} ", std::process::id())
}

/// A path in the outbox that nothing has, for a cut on its way: to its readable name here,
/// or to a folder of the user's (Save As, S5.13), where the working files of a cut never
/// stand. Whatever a Recon that ended left of one goes at a later sweep.
pub fn scratch() -> Result<PathBuf, String> {
    let folder = folder()?;
    std::fs::create_dir_all(&folder)
        .map_err(|err| format!("{} could not be created: {err}", folder.display()))?;
    Ok(folder.join(format!(
        "{}{}.mp4",
        own_cuts(),
        SCRATCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )))
}

/// Every copy the clipboard no longer names and that is older than a while goes. Says how
/// many went.
pub fn sweep(folder: &Path, named: &[PathBuf], now: SystemTime) -> usize {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    let same = |a: &Path, b: &Path| {
        a.as_os_str().to_string_lossy().to_lowercase()
            == b.as_os_str().to_string_lossy().to_lowercase()
    };
    let mine = own_cuts();
    let mut gone = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if named.iter().any(|name| same(name, &path))
            || entry.file_name().to_string_lossy().starts_with(&mine)
        {
            continue;
        }
        let old = entry
            .metadata()
            .and_then(|file| file.modified())
            .ok()
            .and_then(|written| now.duration_since(written).ok())
            .is_some_and(|age| age >= KEPT_FOR);
        if old && std::fs::remove_file(&path).is_ok() {
            gone += 1;
        }
    }
    gone
}

/// The sweep a start makes, and how many bytes the outbox holds after it, for the disk
/// figure.
pub fn sweep_now() -> usize {
    match (folder(), named()) {
        (Ok(folder), Some(named)) => sweep(&folder, &named, SystemTime::now()),
        _ => 0,
    }
}

/// `--video-outbox-time <file> <folder>`: how long the copy a Copy makes takes for a file
/// of this size, written into the folder and taken away again. For S5.12's 1 GB figure.
pub fn time_copy(file: &Path, folder: &Path) -> i32 {
    if let Err(err) = std::fs::create_dir_all(folder) {
        println!("FAIL {}: {err}", folder.display());
        return 1;
    }
    let to = folder.join("timed copy.mp4");
    let _ = std::fs::remove_file(&to);
    let started = std::time::Instant::now();
    let copied = copy_new(file, &to);
    let took = started.elapsed();
    let same = copied
        .as_ref()
        .is_ok_and(|bytes| std::fs::metadata(file).is_ok_and(|from| from.len() == *bytes));
    let _ = std::fs::remove_file(&to);
    match copied {
        Ok(bytes) if same => {
            println!(
                "pass a file of {} is copied whole and flushed in {:.2} s, {:.0} MB a second",
                size_text(bytes),
                took.as_secs_f64(),
                bytes as f64 / 1_048_576.0 / took.as_secs_f64().max(0.001)
            );
            0
        }
        Ok(bytes) => {
            println!("FAIL the copy holds {bytes} bytes, not the file's");
            1
        }
        Err(err) => {
            println!("FAIL {err}");
            1
        }
    }
}

pub fn bytes() -> u64 {
    let Ok(folder) = folder() else {
        return 0;
    };
    std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok())
                .map(|file| file.len())
                .sum()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_the_day_and_the_minute_it_was_made_by_the_local_clock() {
        // 2026-09-21 12:32:10 by the world's clock.
        let made = 1_790_080_330_000u64 - 1_790_080_330_000 % 60_000;
        let world = name_at(made, 0);
        assert!(
            world.starts_with("Recon 20") && world.ends_with(".mp4"),
            "{world}"
        );
        assert_eq!(name_at(0, 0), "Recon 1970-01-01 00.00.mp4");
        assert_eq!(name_at(0, 120), "Recon 1970-01-01 02.00.mp4");
        assert_eq!(name_at(0, -60), "Recon 1969-12-31 23.00.mp4");
        // A leap day, and the day after it.
        assert_eq!(name_at(1_709_208_000_000, 0), "Recon 2024-02-29 12.00.mp4");
        assert_eq!(
            name_at(1_709_208_000_000, 13 * 60),
            "Recon 2024-03-01 01.00.mp4"
        );
        assert!(
            !world.contains(':') && !world.contains('/'),
            "a name Windows takes"
        );
    }

    #[test]
    fn the_sweep_keeps_what_the_clipboard_names_and_what_is_new() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("outbox-sweep-test");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        // A cut this process is writing, and what a Recon that ended left of one.
        let (mine, another) = (
            format!("{}0.mp4.part", own_cuts()),
            "cut 1 0.mp4.part".to_string(),
        );
        for name in ["named.mp4", "old.mp4", "new.mp4", &mine, &another] {
            std::fs::write(folder.join(name), b"x").expect("a file");
        }
        let later = SystemTime::now() + Duration::from_secs(3600);
        let soon = SystemTime::now() + Duration::from_secs(60);
        // A minute on, nothing is old enough to go.
        assert_eq!(sweep(&folder, &[], soon), 0);
        // An hour on, what the clipboard names stays, in whatever case it names it.
        let named = [PathBuf::from(
            folder.join("NAMED.mp4").to_string_lossy().to_uppercase(),
        )];
        assert_eq!(sweep(&folder, &named, later), 3);
        assert!(folder.join("named.mp4").exists());
        assert!(!folder.join("old.mp4").exists() && !folder.join("new.mp4").exists());
        // A cut on its way stays however old it is; one left by another Recon went.
        assert!(folder.join(&mine).exists() && !folder.join(&another).exists());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_copy_is_whole_and_never_over_a_file_that_is_there() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("outbox-copy-test");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder");
        let from = folder.join("from.mp4");
        std::fs::write(&from, vec![7u8; 100_000]).expect("a file");
        let to = folder.join("to.mp4");
        assert_eq!(copy_new(&from, &to), Ok(100_000));
        assert_eq!(std::fs::read(&to).expect("the copy"), vec![7u8; 100_000]);
        assert!(copy_new(&from, &to).is_err(), "written over");
        assert_eq!(std::fs::read(&to).expect("the copy").len(), 100_000);
        let _ = std::fs::remove_dir_all(&folder);
    }
}
