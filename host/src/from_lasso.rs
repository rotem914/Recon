//! The notes Lasso leaves (Rotem, 2026-12-26): his other program, Lasso Master, makes one of
//! each remark in a client's meeting, a picture of the window, the point he clicked and his
//! words, and puts it in a folder beside Recon's documents, `from-lasso`. Recon takes them in,
//! the oldest first: each becomes a document as a capture does, with one callout.
//!
//! The two programs know each other through that folder and nothing else, and the agreement is
//! this. A note is a folder named by its id, the moment he let go of Lasso's key in
//! milliseconds and a counter, `1766789012345-0001`, with `picture.png` and `note.json` in it.
//! A name that starts with a dot is still being written and is left alone; Lasso renames it
//! when it is whole.
//! Recon removes the folder only once its picture and its words are both on disk, and the
//! folder being gone is the one answer Lasso looks for. An id a saved document already holds
//! makes no second one: the id is in the document's record (`store::Record::lasso`). A note that
//! cannot be read stays where it is, never moved and never deleted: Lasso waits three seconds
//! for a folder to go, and then tells him that the note was not taken and is kept.
//!
//! Who does what: a thread here watches the folder and tells the page that notes wait, every
//! quarter of a second while they do. The page answers when nothing is in his hand: it asks
//! for the next note, measures its bubble with the real text, and hands back the document's
//! notes, which are the page's own object here as everywhere; the host then writes the
//! picture, the bubble and the id, and only then does the look below remove the folder. A
//! page that is busy says nothing, and the note waits where it is. While a bubble is open for
//! writing, the note's own moment and the last thing he did in that bubble decide (`next`).
//!
//! The log lines carry ids, sizes, counts and times, never the words: not even the JSON
//! parser's own message, which quotes what it stumbled on.

use std::collections::BTreeMap;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, WAIT_FAILED};
use windows::Win32::Storage::FileSystem::{
    FindCloseChangeNotification, FindFirstChangeNotificationW, FILE_NOTIFY_CHANGE_DIR_NAME,
};
use windows::Win32::System::Threading::WaitForSingleObject;

use crate::editor::NoteStanding;
use crate::source::{self, DecodedFrame, Format};

/// How often the page is told while notes wait, so one that waited for his hand comes within
/// a quarter of a second of it being free.
const TELL_EVERY: Duration = Duration::from_millis(250);
/// The slow look at an empty folder. Windows tells of a new one at once; this is for a folder
/// it does not tell of, and for one deleted and made again behind the watch.
const LOOK_EVERY: Duration = Duration::from_secs(5);
/// How long the notes after it wait for one whose file another program holds, so the order
/// stays the order he spoke in; how often it is tried after that, the others going on; after how
/// long that is no moment's hold any more, and the log says so; and how often it is tried then.
const WAIT_FOR_HELD: Duration = Duration::from_secs(2);
const PASS_HELD: Duration = Duration::from_secs(1);
const FOR_LONG: Duration = Duration::from_secs(10);
const PASS_LONG: Duration = Duration::from_secs(5);
/// How long nothing is taken in after a document could not be written, a full disk for one,
/// twice as long each time up to the second.
const HOLD_OFF: Duration = Duration::from_secs(5);
const HOLD_OFF_AT_MOST: Duration = Duration::from_secs(60);
/// The largest picture there is room for, the longest scrolling capture's: a size a file only
/// claims would otherwise be asked of the memory, and a refusal there ends the program.
const PIXELS_AT_MOST: u64 = 80_000_000;

/// The folder, set once at the start: `from-lasso` beside the documents.
static FOLDER: OnceLock<PathBuf> = OnceLock::new();
/// Notes that did not read, or whose folder would not go.
static TROUBLES: Mutex<BTreeMap<String, Trouble>> = Mutex::new(BTreeMap::new());
/// Until when nothing is taken in, after a write that failed, and how long that was.
static HELD_OFF: Mutex<Option<(Instant, Duration)>> = Mutex::new(None);
/// One note is kept at a time, whoever asks: a page that loads again asks anew while the first
/// ask is still writing.
static KEEPING: Mutex<()> = Mutex::new(());

/// One note's trouble: its first and its last failure, until when it is passed over so the
/// ones after it go on, whether it cannot be read at all, which another look does not change
/// before the next start, and whether the log has said so.
struct Trouble {
    since: Instant,
    last: Instant,
    passed_until: Option<Instant>,
    broken: bool,
    said: bool,
}

impl Trouble {
    fn now() -> Trouble {
        let now = Instant::now();
        Trouble {
            since: now,
            last: now,
            passed_until: None,
            broken: false,
            said: false,
        }
    }

    fn passed_over(&self) -> bool {
        self.broken
            || self
                .passed_until
                .is_some_and(|until| Instant::now() < until)
    }
}

/// `note.json` as Lasso writes it, version 1 of the agreement.
#[derive(serde::Deserialize)]
struct Written {
    version: u32,
    id: String,
    width: u32,
    height: u32,
    scale: f64,
    point: Point,
    clicked: bool,
    #[serde(default, rename = "onRecon")]
    on_recon: bool,
    text: String,
}

#[derive(serde::Deserialize)]
struct Point {
    x: f64,
    y: f64,
}

/// One note as the page is handed it.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Note {
    pub id: String,
    /// The moment he let go of Lasso's key, in milliseconds since 1970, by its id.
    pub made: u64,
    pub width: u32,
    pub height: u32,
    /// How much Windows enlarges things on the screen the picture is from: 1 on his wide one.
    pub scale: f64,
    /// The point he clicked, in the picture's own pixels, always inside it.
    pub x: u32,
    pub y: u32,
    /// False when he spoke without pointing at anything.
    pub clicked: bool,
    /// Whether his pointer rested on Recon as he spoke, pointing at nothing.
    pub on_recon: bool,
    pub text: String,
    /// Whether its words are for the bubble that is open, and make no document.
    pub into_bubble: bool,
}

/// The bubble he has open for writing, as the page tells of it: since when, and when he last did
/// anything in it, both in milliseconds since 1970, the clock a note's id is read on.
#[derive(serde::Deserialize, Clone, Copy)]
pub struct OpenBubble {
    opened: u64,
    touched: u64,
}

/// Why a note does not read.
#[derive(Debug, PartialEq)]
enum Fault {
    /// Another program holds one of its files; it may read in a moment.
    Held(String),
    /// It cannot be read, however often it is tried.
    Broken(String),
}

/// Starts taking the notes in, on a thread of its own that lives as long as Recon. Those
/// already waiting are the first it finds.
pub fn start(app: tauri::AppHandle) -> Result<PathBuf, String> {
    let folder = crate::store::lasso_path()?;
    FOLDER
        .set(folder.clone())
        .map_err(|_| "Lasso's notes are being taken in already".to_string())?;
    let watched = folder.clone();
    std::thread::Builder::new()
        .name("notes from Lasso".into())
        .spawn(move || collect(&app, &watched))
        .map_err(|err| err.to_string())?;
    Ok(folder)
}

fn collect(app: &tauri::AppHandle, folder: &Path) {
    // An id is new only when no document holds it, so the whole store is in the list first.
    crate::editor::wait_store_loaded();
    crate::editor::settle_trashed_notes();
    loop {
        // The watch first and the look after it, so a note landing between the two still ends
        // the wait. A new watch at every turn: a folder deleted and made again is watched again.
        let watch = Watch::on(folder);
        let (waiting, going) = look(folder);
        if waiting > 0 {
            crate::editor::tell_of_notes(app);
        }
        watch.wait(if waiting + going > 0 {
            TELL_EVERY
        } else {
            LOOK_EVERY
        });
    }
}

/// Windows' own word that a folder in this one was made, renamed or removed.
struct Watch(Option<HANDLE>);

impl Watch {
    /// Either program makes the folder when it is missing.
    fn on(folder: &Path) -> Watch {
        let _ = std::fs::create_dir_all(folder);
        let path: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
        Watch(
            unsafe {
                FindFirstChangeNotificationW(
                    PCWSTR(path.as_ptr()),
                    false,
                    FILE_NOTIFY_CHANGE_DIR_NAME,
                )
            }
            .ok(),
        )
    }

    fn wait(&self, at_most: Duration) {
        let told = self
            .0
            .map(|handle| unsafe { WaitForSingleObject(handle, at_most.as_millis() as u32) });
        // Nothing to wait on: the clock alone, and never a loop that spins.
        if told.is_none_or(|told| told == WAIT_FAILED) {
            std::thread::sleep(at_most.min(Duration::from_secs(1)));
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(handle) = self.0 {
            let _ = unsafe { FindCloseChangeNotification(handle) };
        }
    }
}

/// The notes in the folder, by name, which is the order he said them in. A name that starts
/// with a dot is still being written, and a file is no note.
fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort_unstable();
    names
}

/// One look: how many notes wait to be taken in, and how many folders are to go and would not
/// yet. This is the only place that removes a note's folder, and only when a document's record
/// on disk names the note, its picture beside it.
fn look(folder: &Path) -> (usize, usize) {
    let mut waiting = 0;
    let mut going = 0;
    for name in names(folder) {
        match crate::editor::note_standing(&name) {
            NoteStanding::New => waiting += usize::from(!left_alone(&name)),
            // In a document whose save has not landed: neither taken in again nor removed.
            NoteStanding::Unsaved => {}
            NoteStanding::Saved => {
                match std::fs::rename(folder.join(&name), taken(folder, &name)) {
                    Ok(()) => {
                        over(&name);
                        crate::timing(&format!("lasso note {name}: saved, its folder removed"));
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                    Err(err) => {
                        let (for_long, first) = still_there(&name);
                        // Lasso waits three seconds for it, so it is soon tried again; held for
                        // longer than a moment it is no scanner's, and the slow look is enough.
                        going += usize::from(!for_long);
                        if first {
                            crate::timing(&format!(
                                "lasso note {name}: saved, its folder NOT removed yet: {err}"
                            ));
                        }
                    }
                }
            }
        }
    }
    (waiting, going + clear_taken(folder))
}

/// The name a note's folder is given to be deleted under. Windows refuses to delete a folder,
/// or to rename it, while any program reads a file in it, a virus scanner for a moment after
/// it was written, and a deletion that stops half way would leave a note with a part missing.
/// So it goes in one step from where Lasso looks for it, under a name that starts with a dot,
/// which is no note to either program, and is deleted there, in as many tries as it takes.
fn taken(folder: &Path, name: &str) -> PathBuf {
    folder.join(format!(".{name}{TAKEN}"))
}

const TAKEN: &str = ".taken";

/// Deletes what `taken` named, those a crash left among them. How many would not go yet and are
/// soon tried again.
fn clear_taken(folder: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    let mut going = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !(name.starts_with('.') && name.ends_with(TAKEN)) {
            continue;
        }
        let dir = entry.path();
        if std::fs::remove_dir_all(&dir).is_ok() || !dir.exists() {
            over(&name);
        } else {
            going += usize::from(!still_there(&name).0);
        }
    }
    going
}

/// The page asks for the next note it can take, and says which bubble is open for writing, if
/// one is. None while a capture is being picked, which only the host knows of.
#[tauri::command(async)]
pub fn editor_lasso_next(bubble: Option<OpenBubble>) -> Option<Note> {
    let folder = FOLDER.get()?;
    let held_off = HELD_OFF
        .lock()
        .is_ok_and(|held| held.is_some_and(|(until, _)| Instant::now() < until));
    if held_off || crate::selection_on_screen() || crate::editor::picture_on_its_way() {
        return None;
    }
    next(folder, bubble)
}

/// The oldest note, when no bubble is open for writing. His clicks do not reach the site while
/// he holds Lasso's key, so the site does not take the keyboard from Recon, and a bubble he left
/// long ago still stands open. So with one open two moments are compared (Rotem's other half,
/// 2026-12-27), the note's own and the last thing he did in the bubble, the notes in their order:
///
/// - Words said with nothing clicked, his pointer resting on Recon, are for that bubble, and pass
///   the notes that wait for it; words from before he opened it are a note like any other.
/// - A note newer than his last act there says he has moved on. The oldest is given, the ones
///   that waited go first, and the page closes the bubble for it.
/// - An older one waits: he is in the middle of the bubble.
fn next(folder: &Path, bubble: Option<OpenBubble>) -> Option<Note> {
    let mut oldest = None;
    let mut unread = false;
    for name in names(folder) {
        if passed_over(&name) || !matches!(crate::editor::note_standing(&name), NoteStanding::New) {
            continue;
        }
        let note = match read_note(&folder.join(&name), &name) {
            Ok(note) => note,
            Err(fault) => {
                unread |= trouble(folder, &name, fault);
                if unread && bubble.is_none() {
                    return None;
                }
                continue;
            }
        };
        let Some(bubble) = bubble else {
            return Some(note);
        };
        if note.on_recon && !note.clicked && note.made >= bubble.opened {
            return Some(Note {
                into_bubble: true,
                ..note
            });
        }
        if note.made > bubble.touched {
            // One before it is held for a moment still, and the order is kept for that long.
            return (!unread).then(|| oldest.unwrap_or(note));
        }
        oldest.get_or_insert(note);
    }
    None
}

/// When a note was made, by its id. One whose name does not say was made before anything.
fn made_at(id: &str) -> u64 {
    id.split('-')
        .next()
        .and_then(|ms| ms.parse().ok())
        .unwrap_or(0)
}

/// The page hands back a note with the document's notes it made of it, and the document is
/// written: its picture, its bubble and the note's id. Returns the document's number; none
/// when the note is no longer there to take, or turned out unreadable.
#[tauri::command(async)]
pub fn editor_lasso_keep(id: String, notes: serde_json::Value) -> Result<Option<u64>, String> {
    let folder = FOLDER.get().ok_or("Lasso's notes are not being taken in")?;
    let _one_at_a_time = KEEPING.lock().unwrap_or_else(|held| held.into_inner());
    // The id names a folder only when it is one of the notes there, so it is never a path.
    if !names(folder).contains(&id)
        || !matches!(crate::editor::note_standing(&id), NoteStanding::New)
    {
        return Ok(None);
    }
    let dir = folder.join(&id);
    let started = Instant::now();
    let frame = match read_note(&dir, &id).and_then(|note| read_picture(&dir, &note)) {
        Ok(frame) => frame,
        Err(fault) => {
            trouble(folder, &id, fault);
            return Ok(None);
        }
    };
    let (width, height) = (frame.width, frame.height);
    let read_ms = started.elapsed().as_millis();
    match crate::editor::keep_note(&id, frame, notes) {
        Ok(document) => {
            over(&id);
            if let Ok(mut held) = HELD_OFF.lock() {
                *held = None;
            }
            crate::timing(&format!(
                "lasso note {id} is document {document}: {width}x{height} read in {read_ms} ms, written in {} ms",
                started.elapsed().as_millis() - read_ms
            ));
            #[cfg(feature = "stage0-checks")]
            checks::slow_keep();
            Ok(Some(document))
        }
        Err(err) => {
            let first = HELD_OFF.lock().is_ok_and(|mut held| {
                let first = held.is_none();
                let span = held.map_or(HOLD_OFF, |(_, span)| (span * 2).min(HOLD_OFF_AT_MOST));
                *held = Some((Instant::now() + span, span));
                first
            });
            // Said once a stretch: a full disk stays full for hours.
            if first {
                crate::timing(&format!(
                    "lasso note {id} NOT kept, it stays in its folder and is tried again"
                ));
            }
            crate::log(&format!("lasso note {id} NOT kept: {err}"));
            Err(err)
        }
    }
}

/// A note that does not read. True when the ones after it wait for it: a file another program
/// holds is given a moment, so the order stays his. After that it is passed over for a while each
/// time and tried again, the ones after it going on. One that cannot be read is passed over until
/// the next start. Neither is moved: its folder still being there is what tells Lasso.
fn trouble(folder: &Path, name: &str, fault: Fault) -> bool {
    // Gone since it was listed, saved and removed meanwhile, and nothing is wrong with it.
    if !folder.join(name).is_dir() {
        over(name);
        return false;
    }
    let line = {
        let Ok(mut troubles) = TROUBLES.lock() else {
            return false;
        };
        let trouble = troubles
            .entry(name.to_string())
            .or_insert_with(Trouble::now);
        // A file held again after a while in which it read, or nobody asked for it, is a first hold.
        if trouble.last.elapsed() > PASS_LONG * 2 {
            *trouble = Trouble::now();
        }
        trouble.last = Instant::now();
        let since = trouble.since.elapsed();
        let line = match fault {
            Fault::Broken(why) => {
                trouble.broken = true;
                format!("cannot be read, {why}; it stays in its folder, for the next start to try")
            }
            Fault::Held(_) if since < WAIT_FOR_HELD => return true,
            Fault::Held(_) if since < FOR_LONG => {
                trouble.passed_until = Some(trouble.last + PASS_HELD);
                return false;
            }
            Fault::Held(why) => {
                trouble.passed_until = Some(trouble.last + PASS_LONG);
                format!("cannot be read yet, {why}; it stays in its folder and is tried again")
            }
        };
        (!std::mem::replace(&mut trouble.said, true)).then_some(line)
    };
    if let Some(line) = line {
        crate::timing(&format!("lasso note {name} {line}"));
    }
    false
}

fn passed_over(name: &str) -> bool {
    TROUBLES
        .lock()
        .is_ok_and(|troubles| troubles.get(name).is_some_and(Trouble::passed_over))
}

/// Whether the page is not to be told of this one now: it cannot be read, or its file is held for
/// long and the slow look will try it. Told of it, the page would ask four times a second for as
/// long as it lies there.
fn left_alone(name: &str) -> bool {
    TROUBLES.lock().is_ok_and(|troubles| {
        troubles.get(name).is_some_and(|trouble| {
            trouble.broken || (trouble.since.elapsed() >= FOR_LONG && trouble.passed_over())
        })
    })
}

/// A saved note's folder that would not go: whether that has gone on for long, and whether the log
/// is to say so now, once, and not for a moment's refusal.
fn still_there(name: &str) -> (bool, bool) {
    let Ok(mut troubles) = TROUBLES.lock() else {
        return (true, false);
    };
    let trouble = troubles
        .entry(name.to_string())
        .or_insert_with(Trouble::now);
    let since = trouble.since.elapsed();
    let first = since >= WAIT_FOR_HELD && !std::mem::replace(&mut trouble.said, true);
    (since >= FOR_LONG, first)
}

fn over(name: &str) {
    if let Ok(mut troubles) = TROUBLES.lock() {
        troubles.remove(name);
    }
}

fn read(dir: &Path, file: &str) -> Result<Vec<u8>, Fault> {
    std::fs::read(dir.join(file)).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => Fault::Broken(format!("it has no {file}")),
        _ => Fault::Held(format!("its {file} could not be opened: {err}")),
    })
}

/// `note.json`, read and made safe to use: the agreement says the point is inside the picture
/// and the text is one paragraph, and neither is trusted to be.
fn read_note(dir: &Path, name: &str) -> Result<Note, Fault> {
    let broken = |why: &str| Err(Fault::Broken(why.to_string()));
    let bytes = read(dir, "note.json")?;
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let written: Written = serde_json::from_slice(bytes).map_err(|err| {
        let what = match err.classify() {
            serde_json::error::Category::Data => "a field is missing or of another kind",
            _ => "it is not whole JSON",
        };
        Fault::Broken(format!(
            "its note.json does not read, {what}, line {} column {}",
            err.line(),
            err.column()
        ))
    })?;
    if written.version != 1 {
        return Err(Fault::Broken(format!(
            "its note.json is version {}, and this Recon reads version 1",
            written.version
        )));
    }
    // The id decides whether a note was taken in before: one that is not its folder's own
    // could have these words taken for another note's, and removed unread.
    if written.id != name {
        return broken("its note.json names another id");
    }
    if written.width == 0 || written.height == 0 {
        return broken("its note.json gives the picture no size");
    }
    if u64::from(written.width) * u64::from(written.height) > PIXELS_AT_MOST {
        return broken("its note.json gives the picture a size there is no room for");
    }
    let text = written.text.replace("\r\n", "\n").replace('\r', "\n");
    let text = text.trim();
    if text.is_empty() {
        return broken("it has no words");
    }
    let inside = |at: f64, size: u32| at.round().clamp(0.0, (size - 1) as f64) as u32;
    Ok(Note {
        made: made_at(name),
        x: inside(written.point.x, written.width),
        y: inside(written.point.y, written.height),
        id: written.id,
        width: written.width,
        height: written.height,
        scale: written.scale,
        clicked: written.clicked,
        on_recon: written.on_recon,
        text: text.to_string(),
        into_bubble: false,
    })
}

/// `picture.png`, decoded whole by the one decoder every picture goes through, and the size
/// `note.json` says, since the point is in that size.
fn read_picture(dir: &Path, note: &Note) -> Result<DecodedFrame, Fault> {
    let bytes = read(dir, "picture.png")?;
    if source::sniff(&bytes) != Some(Format::Png) {
        return Err(Fault::Broken("its picture.png is not a PNG".into()));
    }
    let broken = |err: &dyn std::fmt::Display| Fault::Broken(format!("its picture.png: {err}"));
    // The size the file claims first, before room is made for its pixels.
    let (width, height) =
        image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Png)
            .into_dimensions()
            .map_err(|err| broken(&err))?;
    if (width, height) != (note.width, note.height) {
        return Err(Fault::Broken(format!(
            "its picture is {width}x{height} and its note.json says {}x{}",
            note.width, note.height
        )));
    }
    source::raster::open(&dir.join("picture.png"), Format::Png, bytes)
        .and_then(|mut picture| picture.frame(0))
        .map_err(|err| broken(&err))
}

/// What the checks need: a Lasso of their own, which writes notes as the agreement says and
/// some that break it, and a look at what the folder, the clipboard and the window say.
#[cfg(feature = "stage0-checks")]
pub mod checks {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use tauri::Manager;
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetTopWindow, GetWindow, GetWindowLongW, IsIconic,
        PostMessageW, GWL_STYLE, GW_HWNDNEXT, GW_HWNDPREV, WM_COMMAND, WS_VISIBLE,
    };

    #[derive(serde::Deserialize)]
    pub struct Put {
        id: String,
        width: u32,
        height: u32,
        scale: f64,
        x: f64,
        y: f64,
        clicked: bool,
        on_recon: bool,
        text: String,
        /// What is wrong with it, if anything: see `put`.
        flaw: Option<String>,
    }

    /// A page as a client's site looks from afar: a bar, a title, lines of text and a button,
    /// none of it flat, so a picture moved by a pixel is another picture.
    fn page(width: u32, height: u32) -> image::RgbImage {
        image::RgbImage::from_fn(width, height, |x, y| {
            let line = y % 40 < 14 && x % 700 > 40 && (x / 9 + y / 40) % 7 != 0;
            image::Rgb(if y < 72 {
                [26, (28 + x % 5) as u8, 38]
            } else if (120..176).contains(&y) && (60..620).contains(&x) {
                [40, 44, 52]
            } else if (300..352).contains(&y) && (60..260).contains(&x) {
                [34, 139, 88]
            } else if line {
                [112, 118, 128]
            } else {
                [246, 247, (248 - (x + y) % 3) as u8]
            })
        })
    }

    /// Puts one note in the folder as Lasso does: written under a dot name, then renamed whole.
    #[tauri::command(async)]
    pub fn editor_lasso_put(note: Put) -> Result<(), String> {
        let folder = FOLDER.get().ok_or("no folder")?;
        let flaw = note.flaw.as_deref().unwrap_or_default();
        let said = |err: std::io::Error| err.to_string();
        let writing = folder.join(format!(".{}", note.id));
        std::fs::create_dir_all(&writing).map_err(said)?;
        if flaw != "no picture" {
            let mut png = std::io::Cursor::new(Vec::new());
            page(note.width, note.height)
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(|err| err.to_string())?;
            let mut png = png.into_inner();
            match flaw {
                "torn picture" => png.truncate(png.len() / 2),
                "not a png" => png = b"GIF89a and nothing more".to_vec(),
                _ => {}
            }
            std::fs::write(writing.join("picture.png"), png).map_err(said)?;
        }
        let json = serde_json::json!({
            "version": if flaw == "version" { 2 } else { 1 },
            "id": if flaw == "another id" { "1-0001" } else { &note.id },
            "width": match flaw {
                "wrong size" => note.width + 10,
                "a size there is no room for" => 60_000,
                _ => note.width,
            },
            "height": if flaw == "a size there is no room for" { 60_000 } else { note.height },
            "scale": note.scale,
            "point": { "x": note.x, "y": note.y },
            "clicked": note.clicked,
            "onRecon": note.on_recon,
            "text": if flaw == "no words" { "  " } else { &note.text },
        });
        let mut json = serde_json::to_vec(&json).map_err(|err| err.to_string())?;
        match flaw {
            "torn json" => json.truncate(json.len() / 2),
            // His words where a number belongs: a parser's message would quote them.
            "words for a number" => {
                json = serde_json::to_vec(
                    &serde_json::json!({ "version": 1, "id": note.id, "width": note.text }),
                )
                .map_err(|err| err.to_string())?
            }
            _ => {}
        }
        if flaw != "no json" {
            std::fs::write(writing.join("note.json"), json).map_err(said)?;
        }
        if flaw == "still being written" {
            return Ok(());
        }
        std::fs::rename(&writing, folder.join(&note.id)).map_err(said)
    }

    #[derive(serde::Serialize)]
    pub struct Left {
        pub waiting: Vec<String>,
        /// How many files those hold together.
        pub files: usize,
        pub writing: Vec<String>,
    }

    fn all(folder: &Path) -> Vec<String> {
        let mut all: Vec<String> = std::fs::read_dir(folder)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .collect()
            })
            .unwrap_or_default();
        all.sort();
        all
    }

    /// What is in the folder.
    #[tauri::command]
    pub fn editor_lasso_left() -> Left {
        let folder = FOLDER.get().cloned().unwrap_or_default();
        let (writing, waiting): (Vec<String>, Vec<String>) =
            all(&folder).into_iter().partition(|n| n.starts_with('.'));
        Left {
            files: waiting.iter().map(|n| all(&folder.join(n)).len()).sum(),
            waiting,
            writing,
        }
    }

    #[derive(serde::Serialize)]
    pub struct Gone {
        pub gone: bool,
        pub after_ms: u128,
        /// At the moment the folder was found gone: a document's record on disk names the note,
        /// holds its words, and has its picture beside it, pixel for pixel the note's own.
        pub record: bool,
        pub words: bool,
        pub picture: bool,
        pub document: u64,
    }

    /// Watches one note's folder from outside, a look every millisecond, from when it is there,
    /// and says what the disk held at the first look that found it gone.
    #[tauri::command(async)]
    pub fn editor_lasso_watch(id: String, text: String, at_most_ms: u64) -> Result<Gone, String> {
        let dir = FOLDER.get().ok_or("no folder")?.join(&id);
        let mut started = Instant::now();
        let mut there = false;
        while (dir.exists() || !there) && started.elapsed() < Duration::from_millis(at_most_ms) {
            if !there && dir.exists() {
                there = true;
                started = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let gone = there && !dir.exists();
        let after_ms = started.elapsed().as_millis();
        let found = crate::store::folder_ids().into_iter().find_map(|document| {
            let dir = crate::store::folder(document).ok()?;
            let record = crate::store::read_record(&dir).ok()?;
            record
                .lasso
                .contains(&id)
                .then_some((document, dir, record))
        });
        let Some((document, dir, record)) = found else {
            return Ok(Gone {
                gone,
                after_ms,
                record: false,
                words: false,
                picture: false,
                document: 0,
            });
        };
        let picture = image::open(dir.join("source.png"))
            .map(|picture| picture.into_rgb8() == page(record.width, record.height))
            .unwrap_or(false);
        Ok(Gone {
            gone,
            after_ms,
            record: true,
            words: record.notes["callouts"]
                .as_array()
                .is_some_and(|c| c.iter().any(|c| c["text"].as_str() == Some(text.as_str()))),
            picture,
            document,
        })
    }

    /// Holds one file open, as a scanner might, for so long: to itself, or shared for reading
    /// alone, so that it reads and its folder cannot be moved.
    fn hold(file: &Path, for_ms: u64, shared: bool) -> Result<(), String> {
        use std::os::windows::fs::OpenOptionsExt;
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(u32::from(shared)) // 1 is FILE_SHARE_READ
            .open(file)
            .map_err(|err| err.to_string())?;
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(for_ms));
            drop(held);
        });
        Ok(())
    }

    /// One of a note's files held.
    #[tauri::command]
    pub fn editor_lasso_hold(
        id: String,
        file: String,
        for_ms: u64,
        shared: bool,
    ) -> Result<(), String> {
        let folder = FOLDER.get().ok_or("no folder")?;
        hold(&folder.join(id).join(file), for_ms, shared)
    }

    /// One document's record held, so its next save alone is refused.
    #[tauri::command]
    pub fn editor_lasso_hold_record(document: u64, for_ms: u64) -> Result<(), String> {
        let dir = crate::store::folder(document)?;
        hold(&dir.join("document.json"), for_ms, false)
    }

    /// A file opened by name, as a double-click in Explorer opens it.
    #[tauri::command(async)]
    pub fn editor_lasso_open_named(path: String) -> Result<u128, String> {
        crate::editor::open_file_saying(Path::new(&path))
    }

    /// Cancels the dialogs of Windows' that this process has open, by their own message, since a
    /// key reaches no window on a desktop nobody looks at. How many there were.
    #[tauri::command]
    pub fn editor_lasso_cancel_dialogs() -> u32 {
        let mut cancelled = 0;
        let mut next = unsafe { GetTopWindow(None) };
        while let Ok(hwnd) = next {
            let mut class = [0u16; 16];
            let length = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
            if String::from_utf16_lossy(&class[..length]) == "#32770"
                && crate::platform::window_owner(hwnd).pid == std::process::id()
            {
                let _ = unsafe { PostMessageW(Some(hwnd), WM_COMMAND, WPARAM(2), LPARAM(0)) }; // IDCANCEL
                cancelled += 1;
            }
            next = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
        }
        cancelled
    }

    /// How long a keep and a show take between the host's own part and the page's hearing of
    /// it, so a check can do something in between.
    static SLOW_KEEP_MS: AtomicU64 = AtomicU64::new(0);
    static SLOW_SHOW_MS: AtomicU64 = AtomicU64::new(0);

    #[tauri::command]
    pub fn editor_lasso_slow(keep_ms: u64, show_ms: u64) {
        SLOW_KEEP_MS.store(keep_ms, Ordering::SeqCst);
        SLOW_SHOW_MS.store(show_ms, Ordering::SeqCst);
    }

    pub fn slow_keep() {
        std::thread::sleep(Duration::from_millis(SLOW_KEEP_MS.load(Ordering::SeqCst)));
    }

    pub fn slow_show() {
        std::thread::sleep(Duration::from_millis(SLOW_SHOW_MS.load(Ordering::SeqCst)));
    }

    /// The same note handed back twice at the same moment, as by a page that loads again while
    /// its first ask is still writing: the documents the two made.
    #[tauri::command(async)]
    pub fn editor_lasso_twice(id: String, notes: serde_json::Value) -> Vec<Option<u64>> {
        let asks: Vec<_> = (0..2)
            .map(|_| {
                let (id, notes) = (id.clone(), notes.clone());
                std::thread::spawn(move || editor_lasso_keep(id, notes))
            })
            .collect();
        asks.into_iter()
            .map(|ask| ask.join().ok().and_then(Result::ok).flatten())
            .collect()
    }

    /// The rename alone, for a note left under its dot name.
    #[tauri::command]
    pub fn editor_lasso_rename(id: String) -> Result<(), String> {
        let folder = FOLDER.get().ok_or("no folder")?;
        std::fs::rename(folder.join(format!(".{id}")), folder.join(&id))
            .map_err(|err| err.to_string())
    }

    /// The timing log, where a product run keeps its lines about the notes.
    #[tauri::command]
    pub fn editor_timing_log() -> String {
        crate::logfile::checks_path()
            .ok()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default()
    }

    /// Empties the folder, for a section that starts from nothing.
    pub fn reset() {
        if let Some(folder) = FOLDER.get() {
            let _ = std::fs::remove_dir_all(folder);
            let _ = std::fs::create_dir_all(folder);
        }
    }

    static NEIGHBOUR: Mutex<Option<std::process::Child>> = Mutex::new(None);

    /// Another program's window over the editor's, or gone again. Unlike `editor_stand_in` it
    /// need not be the one in front, which a desktop nobody looks at does not have.
    #[tauri::command(async)]
    pub fn editor_neighbour(on: bool) -> Result<bool, String> {
        let mut slot = NEIGHBOUR.lock().map_err(|_| "poisoned")?;
        if let Some(mut child) = slot.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if !on {
            return Ok(false);
        }
        let child =
            std::process::Command::new(std::env::current_exe().map_err(|err| err.to_string())?)
                .arg("--stand-in-window")
                .stdout(std::process::Stdio::null())
                .spawn()
                .map_err(|err| err.to_string())?;
        let pid = child.id();
        *slot = Some(child);
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(50));
            let mut next = unsafe { GetTopWindow(None) };
            while let Ok(hwnd) = next {
                let shown = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32 & WS_VISIBLE.0 != 0;
                if shown && crate::platform::window_owner(hwnd).pid == pid {
                    return Ok(true);
                }
                next = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
            }
        }
        Err("the neighbour's window never came".into())
    }

    #[derive(serde::Serialize, PartialEq)]
    pub struct Surroundings {
        /// How often this Recon opened the clipboard, which nothing is put on it without.
        pub clipboard: u32,
        /// The window in front, as Windows names it; 0 on a desktop that has none.
        pub front: isize,
        /// How many shown windows lie over the editor's.
        pub over: u32,
        /// The editor's own state, read from the window's style, since a desktop nobody looks at
        /// calls every window on it invisible.
        pub shown: bool,
        pub minimized: bool,
    }

    /// What a note must leave exactly as it found it.
    #[tauri::command]
    pub fn editor_surroundings(app: tauri::AppHandle) -> Result<Surroundings, String> {
        let window = app
            .get_webview_window("editor")
            .ok_or("there is no editor window")?;
        let editor = window.hwnd().map_err(|err| err.to_string())?;
        let shown = |hwnd| unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32 & WS_VISIBLE.0 != 0;
        let mut over = 0;
        let mut above = unsafe { GetWindow(editor, GW_HWNDPREV) };
        while let Ok(hwnd) = above {
            if shown(hwnd) {
                over += 1;
            }
            above = unsafe { GetWindow(hwnd, GW_HWNDPREV) };
        }
        Ok(Surroundings {
            clipboard: crate::clipboard::OPENED.load(Ordering::SeqCst),
            front: unsafe { GetForegroundWindow() }.0 as isize,
            over,
            shown: shown(editor),
            minimized: unsafe { IsIconic(editor) }.as_bool(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the test's own under the test executable's, inside the project, never the
    /// system's temporary one, and `from-lasso` in it.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::current_exe()
            .expect("the test executable")
            .with_file_name(format!("lasso-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let folder = dir.join("from-lasso");
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn done(folder: &Path) {
        let _ = std::fs::remove_dir_all(folder.parent().unwrap());
    }

    const WORDS: &str = "הכפתור Send צריך להיות כחול";

    fn json(id: &str) -> serde_json::Value {
        serde_json::json!({
            "version": 1, "id": id, "width": 40, "height": 30, "scale": 1.0,
            "point": { "x": 12, "y": 7 }, "clicked": true, "onRecon": false, "text": WORDS,
        })
    }

    fn put(folder: &Path, id: &str, note: &serde_json::Value) {
        let dir = folder.join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("note.json"), serde_json::to_vec(note).unwrap()).unwrap();
        image::RgbImage::from_fn(40, 30, |x, y| image::Rgb([x as u8, y as u8, 9]))
            .save(dir.join("picture.png"))
            .unwrap();
    }

    fn why(fault: Fault) -> String {
        match fault {
            Fault::Held(why) | Fault::Broken(why) => why,
        }
    }

    #[test]
    fn a_note_reads_as_the_agreement_says_it() {
        let folder = scratch("reads");
        let id = "1766789012345-0001";
        put(&folder, id, &json(id));
        let note = read_note(&folder.join(id), id).unwrap();
        assert_eq!((note.x, note.y, note.clicked), (12, 7, true));
        assert_eq!(note.text, WORDS);
        assert_eq!((note.made, note.on_recon), (1766789012345, false));
        let picture = read_picture(&folder.join(id), &note).unwrap();
        assert_eq!((picture.width, picture.height), (40, 30));
        assert_eq!(&picture.rgba[4 * (40 * 7 + 12)..][..4], &[12, 7, 9, 255]);
        // A mark some writers put at a text's start is no part of it, a field this Recon does
        // not know is passed over, and one from before `onRecon` reads as if it said false.
        let mut more = json(id);
        more.as_object_mut().unwrap().remove("onRecon");
        more["later"] = "a field of a later Lasso".into();
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend(serde_json::to_vec(&more).unwrap());
        std::fs::write(folder.join(id).join("note.json"), bytes).unwrap();
        assert_eq!(read_note(&folder.join(id), id).unwrap(), note);
        done(&folder);
    }

    #[test]
    fn a_point_outside_is_brought_to_the_edge_and_the_text_is_trimmed() {
        let folder = scratch("point");
        let id = "1766789012345-0002";
        let mut out = json(id);
        out["point"] = serde_json::json!({ "x": 40.0, "y": -3.2 });
        out["text"] = "  one\r\ntwo \n".into();
        put(&folder, id, &out);
        let note = read_note(&folder.join(id), id).unwrap();
        assert_eq!((note.x, note.y), (39, 0));
        assert_eq!(note.text, "one\ntwo");
        done(&folder);
    }

    /// Every way a note can be unreadable is told apart, and none of them quotes his words.
    #[test]
    fn what_cannot_be_read_says_why_and_never_his_words() {
        let folder = scratch("broken");
        let id = "1766789012345-0003";
        let dir = folder.join(id);
        let told = |note: serde_json::Value| {
            put(&folder, id, &note);
            why(read_note(&dir, id).unwrap_err())
        };
        let with = |field: &str, value: serde_json::Value| {
            let mut note = json(id);
            note[field] = value;
            note
        };
        let mut said = vec![
            told(with("version", 2.into())),
            told(with("id", "1766789012345-0004".into())),
            told(with("width", 0.into())),
            // A size nothing could hold, which the memory would be asked for.
            told(with("width", 3_000_000_000_u32.into())),
            told(with("text", "  \n ".into())),
            // His words where something else belongs: the parser's own message would quote them.
            told(with("width", WORDS.into())),
            told(with("point", WORDS.into())),
            told(with("clicked", WORDS.into())),
            told(with("onRecon", WORDS.into())),
        ];
        std::fs::write(dir.join("note.json"), "{\"version\":1,\"text\":\"הכפתור").unwrap();
        said.push(why(read_note(&dir, id).unwrap_err()));
        std::fs::remove_file(dir.join("note.json")).unwrap();
        said.push(why(read_note(&dir, id).unwrap_err()));
        let different: std::collections::BTreeSet<&String> = said.iter().collect();
        assert!(different.len() >= 8, "{said:?}");
        put(&folder, id, &json(id));
        let note = read_note(&dir, id).unwrap();
        // The last is a PNG whose first bytes claim 50000 by 50000 pixels, and has none: told
        // by the claim, before ten gigabytes are asked for.
        let mut claims = std::fs::read(dir.join("picture.png")).unwrap();
        claims[16..24].copy_from_slice(&[0, 0, 0xC3, 0x50, 0, 0, 0xC3, 0x50]);
        let mut crc = !0u32;
        for byte in &claims[12..29] {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
            }
        }
        claims[29..33].copy_from_slice(&(!crc).to_be_bytes());
        for bytes in [
            &b"GIF89a"[..],
            &b"\x89PNG\r\n\x1a\n and no more"[..],
            &claims,
        ] {
            std::fs::write(dir.join("picture.png"), bytes).unwrap();
            said.push(why(read_picture(&dir, &note).err().unwrap()));
        }
        assert!(
            said.last().unwrap().contains("50000x50000"),
            "the size it claims is what is told: {said:?}"
        );
        put(&folder, id, &json(id));
        let larger = Note {
            width: 41,
            ..note.clone()
        };
        said.push(why(read_picture(&dir, &larger).err().unwrap()));
        std::fs::remove_file(dir.join("picture.png")).unwrap();
        said.push(why(read_picture(&dir, &note).err().unwrap()));
        for line in &said {
            assert!(
                !line.contains("Send") && !line.contains("הכפתור"),
                "his words are in {line:?}"
            );
        }
        done(&folder);
    }

    #[test]
    fn notes_come_by_name_and_a_broken_one_is_passed_over_where_it_lies() {
        let folder = scratch("order");
        let ids = [
            "1766789012345-0001",
            "1766789012345-0002",
            "1766789012999-0001",
        ];
        for id in ids.iter().rev() {
            put(&folder, id, &json(id));
        }
        std::fs::create_dir_all(folder.join(".1766789000000-0001")).unwrap();
        std::fs::write(folder.join("desktop.ini"), "no note").unwrap();
        assert_eq!(names(&folder), ids);
        assert_eq!(next(&folder, None).unwrap().id, ids[0]);
        assert_eq!(made_at(ids[2]), 1766789012999);
        assert_eq!((made_at("notes"), made_at("-5-0001")), (0, 0));
        // One that cannot be read is passed at the ask that meets it, and the next is given. It
        // stays whole where it is, which is what tells Lasso, and the page is not told of it.
        let broken = folder.join(ids[0]).join("note.json");
        std::fs::write(&broken, "{").unwrap();
        assert_eq!(next(&folder, None).unwrap().id, ids[1]);
        assert_eq!(names(&folder), ids);
        assert!(folder.join(ids[0]).join("picture.png").is_file());
        assert!(passed_over(ids[0]) && left_alone(ids[0]));
        assert!(!passed_over(ids[1]) && !left_alone(ids[1]));
        // No second look before the next start, which begins with nothing in its way.
        std::fs::write(&broken, serde_json::to_vec(&json(ids[0])).unwrap()).unwrap();
        assert_eq!(next(&folder, None).unwrap().id, ids[1]);
        over(ids[0]);
        assert_eq!(next(&folder, None).unwrap().id, ids[0]);
        // One gone since it was listed is no broken one.
        assert!(!trouble(
            &folder,
            "1766789012345-0009",
            Fault::Broken("it has no note.json".into())
        ));
        assert!(!passed_over("1766789012345-0009"));
        done(&folder);
    }

    /// With a bubble open for writing the moments decide: a note newer than his last act in it
    /// says he has moved on, and the ones that waited come first; an older one waits; words said
    /// over Recon since he opened it are for it, and pass the ones that wait.
    #[test]
    fn an_open_bubble_is_weighed_against_the_notes_own_moment() {
        let folder = scratch("bubble");
        let id = |ms: u64| format!("{ms}-0001");
        let put_one = |ms: u64, clicked: bool, on_recon: bool| {
            let mut note = json(&id(ms));
            note["clicked"] = clicked.into();
            note["onRecon"] = on_recon.into();
            put(&folder, &id(ms), &note);
        };
        let ask = |opened: u64, touched: u64| {
            next(&folder, Some(OpenBubble { opened, touched }))
                .map(|note| (note.made, note.into_bubble))
        };
        // One made before his last key waits, one made in the same millisecond too, and one made
        // after it is taken.
        put_one(5000, true, false);
        assert_eq!(ask(1000, 6000), None);
        assert_eq!(ask(1000, 5000), None);
        assert_eq!(ask(1000, 4999), Some((5000, false)));
        // Two that wait are released by a newer one, the oldest first.
        put_one(5500, true, false);
        assert_eq!(ask(1000, 6000), None);
        put_one(6500, false, false);
        assert_eq!(ask(1000, 6000), Some((5000, false)));
        // Words said over Recon: into the bubble open since before them, past the ones that wait;
        // but not once a newer note has shown he moved on, nor into one he opened after them.
        put_one(5800, false, true);
        assert_eq!(ask(1000, 6000), Some((5800, true)));
        assert_eq!(ask(1000, 5400), Some((5000, false)));
        assert_eq!(ask(5900, 5900), Some((5000, false)));
        std::fs::remove_dir_all(folder.join(id(6500))).unwrap();
        assert_eq!(ask(5900, 5900), None);
        assert_eq!(ask(5800, 5800), Some((5800, true)));
        // With no bubble open they are notes like any other, in their order.
        assert_eq!(next(&folder, None).map(|note| note.made), Some(5000));
        std::fs::remove_dir_all(folder.join(id(5000))).unwrap();
        std::fs::remove_dir_all(folder.join(id(5500))).unwrap();
        let words = next(&folder, None).unwrap();
        assert_eq!((words.made, words.into_bubble), (5800, false));
        done(&folder);
    }

    /// A note's folder goes in one step from where Lasso looks for it, and is deleted out of its
    /// way: held by another program it stays whole, and what a crash left half deleted is cleared.
    #[test]
    fn a_folder_goes_in_one_step_or_not_at_all() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = scratch("goes");
        let id = "1766789012345-0041";
        put(&folder, id, &json(id));
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(folder.join(id).join("picture.png"))
            .unwrap();
        assert!(std::fs::rename(folder.join(id), taken(&folder, id)).is_err());
        assert!(folder.join(id).join("note.json").is_file());
        assert_eq!(still_there(id), (false, false), "a moment is not said");
        drop(held);
        std::fs::rename(folder.join(id), taken(&folder, id)).unwrap();
        assert!(!folder.join(id).exists());
        assert!(names(&folder).is_empty(), "it is no note to either program");
        // Read again under its new name, it is tried at the next look, and one being written
        // beside it is left alone.
        std::fs::create_dir_all(folder.join(".1766789099999-0001")).unwrap();
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(taken(&folder, id).join("picture.png"))
            .unwrap();
        assert_eq!(clear_taken(&folder), 1);
        drop(held);
        assert_eq!(clear_taken(&folder), 0);
        assert!(!taken(&folder, id).exists());
        assert!(folder.join(".1766789099999-0001").is_dir());
        done(&folder);
    }

    /// Two short holds with a while between them, in which it read or nobody asked, are two: the
    /// second is waited for as the first was (review). Held all along it is passed over, for a
    /// moment each time and then for longer, always in its folder and always tried again.
    #[test]
    fn a_held_note_is_tried_again_for_as_long_as_it_takes() {
        let folder = scratch("long-held");
        let id = "1766789012345-0051";
        put(&folder, id, &json(id));
        let held = || Fault::Held("its note.json could not be opened".into());
        assert!(trouble(&folder, id, held()));
        assert!(!passed_over(id));
        let ago = |seconds| Instant::now() - Duration::from_secs(seconds);
        let first_and_last = |since, last| {
            let mut troubles = TROUBLES.lock().unwrap();
            let trouble = troubles.get_mut(id).unwrap();
            trouble.since = ago(since);
            trouble.last = ago(last);
        };
        first_and_last(15, 15);
        assert!(trouble(&folder, id, held()), "it is waited for again");
        first_and_last(5, 1);
        assert!(!trouble(&folder, id, held()));
        assert!(passed_over(id) && !left_alone(id), "soon tried again");
        first_and_last(15, 1);
        assert!(!trouble(&folder, id, held()));
        assert!(passed_over(id) && left_alone(id), "left to the slow look");
        assert!(folder.join(id).join("note.json").is_file());
        // Its time over, it is asked for again, and comes when it reads.
        TROUBLES.lock().unwrap().get_mut(id).unwrap().passed_until = Some(Instant::now());
        assert!(!passed_over(id) && !left_alone(id));
        assert_eq!(next(&folder, None).unwrap().id, id);
        done(&folder);
    }

    /// One another program holds is waited for a moment, so the order stays his; after that the
    /// ones behind it come, and it is tried again now and then until it reads.
    #[test]
    fn a_held_note_is_waited_for_a_moment_and_then_passed() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = scratch("held");
        let ids = ["1766789012345-0031", "1766789012345-0032"];
        for id in ids {
            put(&folder, id, &json(id));
        }
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(folder.join(ids[0]).join("note.json"))
            .unwrap();
        assert_eq!(next(&folder, None), None, "the one after it waits for it");
        let open = Some(OpenBubble {
            opened: 1000,
            touched: 1000,
        });
        assert_eq!(next(&folder, open), None, "and so with a bubble left open");
        let mut words = json(ids[1]);
        words["clicked"] = false.into();
        words["onRecon"] = true.into();
        put(&folder, ids[1], &words);
        assert_eq!(
            next(&folder, open).map(|note| (note.id, note.into_bubble)),
            Some((ids[1].to_string(), true)),
            "words for his bubble are in no order with it"
        );
        std::thread::sleep(WAIT_FOR_HELD);
        assert_eq!(next(&folder, None).unwrap().id, ids[1]);
        assert!(passed_over(ids[0]));
        drop(held);
        std::thread::sleep(PASS_HELD);
        assert_eq!(next(&folder, None).unwrap().id, ids[0]);
        done(&folder);
    }

    /// Windows says at once that a folder was renamed into place, and the wait ends there, long
    /// before its own end; a folder deleted and made again is watched again at the next turn.
    #[test]
    fn a_note_renamed_into_place_ends_the_wait_at_once() {
        let folder = scratch("watch");
        for turn in 0..2 {
            std::fs::create_dir_all(folder.join(".writing")).unwrap();
            let watch = Watch::on(&folder);
            assert!(watch.0.is_some(), "Windows gave no watch");
            let from = folder.join(".writing");
            let to = folder.join(format!("1766789012345-000{turn}"));
            let lasso = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(120));
                std::fs::rename(from, to).unwrap();
            });
            let started = Instant::now();
            watch.wait(Duration::from_secs(8));
            let waited = started.elapsed();
            assert!(
                waited > Duration::from_millis(100) && waited < Duration::from_millis(370),
                "the wait ended after {waited:?}"
            );
            lasso.join().unwrap();
            drop(watch);
            std::fs::remove_dir_all(&folder).unwrap();
        }
        assert!(Watch::on(&folder).0.is_some() && folder.is_dir());
        done(&folder);
    }
}
