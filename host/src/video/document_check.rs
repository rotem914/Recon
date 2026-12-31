//! S5.9 (a)'s check: a recording as a document, in a store of this check's own.
//!
//! `--video-document <folder>` makes a store under `<folder>/data`, laid out as the user's
//! own application data is, so the same folder can be handed to a Recon from before
//! recordings (`host/checks/recording-store.mjs`). It keeps two picture documents there,
//! records the window that counts (`engine_check.rs`) through the store's own door, and
//! holds the store to what the plan's 3.7 says of it: the recording written into its own
//! document's folder as it runs, the record of its own kind written last, the thumbnail and
//! its branch, the timeline's line, the storage figure, the trash and the way back, a
//! recording whose Recon was killed, and one that kept nothing. "After a restart" is this
//! program started again, which reads the store as a start does and says what it sees.
//!
//! `--video-document-child <folder> list` is that start. `record` records until it is
//! ended from outside. `compat` is this build on a store and a trash that a Recon from
//! before recordings wrote: every document opened, deleted and brought back, every trashed
//! one brought back and deleted again, each folder the same bytes after as before.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use image::ImageEncoder;

use super::engine::{engine, Faults, Why, KEPT, WORKING};
use super::engine_check::{Scene, SIZE};
use super::judge::Tally;
use super::listen::Sounds;
use super::recorded;
use super::saver;
use super::still::Index;
use crate::store::{self, Record, SourceRecord};

/// Where the check's store stands under its folder: as `%LOCALAPPDATA%\Recon\documents`
/// stands under the user's own data.
fn root(folder: &Path) -> PathBuf {
    folder
        .join("data")
        .join("Local")
        .join("Recon")
        .join("documents")
}

/// Every file of a folder by name, each as its length and a hash of its bytes.
fn files(dir: &Path) -> BTreeMap<String, (u64, u64)> {
    let mut found = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        if let Ok(bytes) = std::fs::read(entry.path()) {
            // FNV-1a over the bytes: enough to tell a file that changed from one that did not.
            let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
                (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
            });
            found.insert(
                entry.file_name().to_string_lossy().to_string(),
                (bytes.len() as u64, hash),
            );
        }
    }
    found
}

fn names(dir: &Path) -> Vec<String> {
    files(dir).into_keys().collect()
}

/// The bytes of every file under the store's documents, as a walk counts them.
fn walked(root: &Path) -> (u32, u64) {
    let mut total = (0, 0);
    for id in store::folder_ids() {
        let dir = root.join(id.to_string());
        if dir.join("document.json").is_file() {
            total.0 += 1;
            total.1 += files(&dir).values().map(|(len, _)| len).sum::<u64>();
        }
    }
    total
}

/// What this program sees of the store, a line for each thing: the timeline, the storage
/// figure and the trash. Two programs that see the same say the same lines.
fn view() -> Vec<String> {
    let mut lines: Vec<String> = crate::editor::editor_documents()
        .iter()
        .map(|d| {
            format!(
                "timeline {} {}x{} seconds={} recovered={} linked={}",
                d.id,
                d.width,
                d.height,
                d.seconds
                    .map_or("none".to_string(), |seconds| format!("{seconds:.4}")),
                d.recovered,
                d.linked
            )
        })
        .collect();
    let storage = crate::editor::editor_storage();
    lines.push(format!(
        "storage {} documents {} bytes",
        storage.documents, storage.bytes
    ));
    lines.extend(
        crate::editor::editor_trash_documents()
            .iter()
            .map(|t| format!("trash {} {}x{}", t.id, t.width, t.height)),
    );
    lines
}

/// This program started again on the same store: what a start sees, once it has looked at
/// every recording left unfinished.
fn restarted(folder: &Path) -> Result<Vec<String>, String> {
    let program = std::env::current_exe().map_err(|err| err.to_string())?;
    let out = Command::new(program)
        .args([
            "--video-document-child",
            &folder.display().to_string(),
            "list",
        ])
        .output()
        .map_err(|err| format!("this program started again: {err}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    if !text.lines().any(|line| line == "seen") {
        return Err(format!("the start did not finish: {text}"));
    }
    Ok(text
        .lines()
        .filter(|line| {
            ["timeline ", "storage ", "trash "]
                .iter()
                .any(|kind| line.starts_with(kind))
        })
        .map(str::to_string)
        .collect())
}

/// A small picture as a PNG.
fn png(width: u32, height: u32, colour: [u8; 4]) -> Result<Vec<u8>, String> {
    let pixels: Vec<u8> = (0..width * height).flat_map(|_| colour).collect();
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&pixels, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|err| err.to_string())?;
    Ok(png)
}

/// A picture document written whole, as a capture is kept.
fn picture(colour: [u8; 4]) -> Result<u64, String> {
    let id = crate::editor::issue_document_id();
    let record = Record {
        schema: store::SCHEMA,
        id,
        created_ms: id,
        modified_ms: id,
        width: 640,
        height: 400,
        source: SourceRecord::Capture,
        notes: serde_json::json!({ "callouts": [{ "id": "c1", "text": "a note, הערה" }] }),
        lasso: Vec::new(),
    };
    store::write_whole(
        &record,
        &png(640, 400, colour)?,
        Some(&png(320, 200, colour)?),
    )?;
    Ok(id)
}

/// The size a thumbnail of a picture takes: fitted into 320 by 200, never enlarged.
fn fitted(width: u32, height: u32) -> (u32, u32) {
    let scale = (320.0 / f64::from(width))
        .min(200.0 / f64::from(height))
        .min(1.0);
    (
        ((f64::from(width) * scale).round() as u32).max(1),
        ((f64::from(height) * scale).round() as u32).max(1),
    )
}

fn size_of_png(bytes: &[u8]) -> Option<(u32, u32)> {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

pub fn run(folder: &Path) -> i32 {
    let mut tally = Tally::default();
    if saver::running() {
        tally.check(
            false,
            "a screen saver is on the screen, so nothing can be recorded and judged",
        );
        return tally.code();
    }
    if let Err(err) = whole(folder, &mut tally) {
        tally.check(false, &err);
    }
    tally.code()
}

fn whole(folder: &Path, tally: &mut Tally) -> Result<(), String> {
    let data = folder.join("data");
    let _ = std::fs::remove_dir_all(&data);
    let root = root(folder);
    std::fs::create_dir_all(&root).map_err(|err| format!("{}: {err}", root.display()))?;
    store::set_root(root.clone());
    recorded::clear();
    let trash = store::trash_root()?;

    println!("=== two pictures and a recording");
    let pictures = [picture([200, 60, 60, 255])?, picture([60, 60, 200, 255])?];
    crate::editor::load_store();
    crate::editor::wait_store_loaded();
    let mut scene = Scene::open()?;
    let (id, ready) = recorded::prepare(scene.rect, false, Sounds::default(), Faults::default())
        .map_err(|refused| refused.to_string())?;
    let dir = store::folder(id)?;
    scene.play(0.4);
    engine().begin()?;
    let began = Instant::now();
    scene.play(1.0);
    let length = |name: &str| std::fs::metadata(dir.join(name)).map_or(0, |file| file.len());
    let early = length(WORKING);
    let (no_record, unlisted) = (
        !dir.join("document.json").exists(),
        !crate::editor::editor_documents().iter().any(|d| d.id == id),
    );
    scene.play(2.0);
    let late = length(WORKING);
    let clock = began.elapsed().as_secs_f64();
    engine().stop();
    let finished =
        recorded::finish(Duration::from_secs(30), || true).ok_or("the recording never ended")?;
    drop(scene);
    let made = finished
        .document?
        .ok_or_else(|| format!("nothing was kept: {}", finished.ended.why))?;
    println!(
        "made ready in {:.0} ms at {}x{}; recorded {clock:.2} s by this check's clock; the document: {made:?}",
        ready.took.as_secs_f64() * 1000.0,
        ready.shape.width,
        ready.shape.height
    );
    tally.check(
        early > 0 && late > early && no_record && unlisted,
        &format!(
            "while it is being made a recording is written into its own document's folder as it runs, and is no document yet: its working file there stood at {early} bytes a second in and {late} three seconds in; a record there: {}; on the timeline: {}",
            !no_record, !unlisted
        ),
    );
    let held = names(&dir);
    tally.check(
        held == ["document.json", KEPT, "thumb.png"] && finished.id == id,
        &format!("kept, its folder holds the recording, its record and its thumbnail, and nothing else: {held:?}"),
    );
    let record = store::read_record(&dir)?;
    let index = Index::of(&dir.join(KEPT))?;
    let said = match record.source {
        SourceRecord::Recording {
            seconds,
            pictures,
            recovered,
            ..
        } => Some((seconds, pictures, recovered)),
        _ => None,
    };
    tally.check(
        said.is_some_and(|(seconds, pictures, recovered)| {
            (seconds - clock).abs() < 0.2
                && seconds == index.length
                && pictures as usize == index.len()
                && !recovered
        }) && (record.width, record.height) == SIZE
            && (index.width, index.height) == SIZE
            && record.id == id,
        &format!(
            "its record is of the kind recording and says what the file itself says: {said:?} as (seconds, pictures, recovered) for {clock:.2} s recorded, {} pictures and {:.4} s by the file's own index; {}x{} where the window is {}x{}",
            index.len(),
            index.length,
            record.width,
            record.height,
            SIZE.0,
            SIZE.1
        ),
    );
    let thumb = std::fs::read(dir.join("thumb.png")).map_err(|err| err.to_string())?;
    let wanted = fitted(SIZE.0, SIZE.1);
    tally.check(
        size_of_png(&thumb) == Some(wanted),
        &format!(
            "its thumbnail is written at the size the timeline keeps one at for a picture this size: {:?} where {wanted:?} is wanted",
            size_of_png(&thumb)
        ),
    );
    let lines = crate::editor::editor_documents();
    let ids: Vec<u64> = lines.iter().map(|d| d.id).collect();
    tally.check(
        ids == [pictures[0], pictures[1], id]
            && lines[2].seconds == Some(index.length)
            && !lines[2].recovered
            && lines[..2].iter().all(|d| d.seconds.is_none()),
        &format!(
            "the timeline lists it after the two pictures, by when it was made, with its length where a picture has none: {:?}",
            lines
                .iter()
                .map(|d| (d.id, d.seconds))
                .collect::<Vec<_>>()
        ),
    );
    let figure = store::storage();
    let counted = walked(&root);
    let alone: u64 = files(&dir).values().map(|(len, _)| len).sum();
    tally.check(
        figure == counted && figure.0 == 3,
        &format!(
            "the storage figure counts the recording: {} documents and {} bytes, where a walk of the folders counts {} and {}; the recording's folder is {alone} of them",
            figure.0, figure.1, counted.0, counted.1
        ),
    );

    println!("=== the thumbnail's branch");
    let asked = recorded::thumbnail(id)?;
    std::fs::remove_file(dir.join("thumb.png")).map_err(|err| err.to_string())?;
    let again = recorded::thumbnail(id)?;
    tally.check(
        asked == thumb
            && size_of_png(&again) == Some(wanted)
            && std::fs::read(dir.join("thumb.png")).is_ok_and(|kept| kept == again)
            && !dir.join("source.png").exists(),
        &format!(
            "asked for, the kept thumbnail is handed over as it is; with it gone, one picture is decoded from the recording itself and it is written again, {:?}, and no picture file is looked for or made",
            size_of_png(&again)
        ),
    );
    tally.check(
        again == thumb,
        &format!(
            "and made again it is the same picture, byte for byte: {} bytes then and {} now",
            thumb.len(),
            again.len()
        ),
    );

    println!("=== after a restart");
    let (here, there) = (view(), restarted(folder)?);
    tally.check(
        here == there && there.iter().any(|line| line.starts_with(&format!("timeline {id} "))),
        &format!("started again on the same store, Recon sees what this run sees, the recording with its length among it: {there:?}{}",
            if here == there { String::new() } else { format!(", where this run sees {here:?}") }),
    );

    println!("=== the trash, and back");
    let before = files(&dir);
    let figure_with = store::storage();
    crate::editor::editor_delete_document(id)?;
    let in_trash = trash.join(id.to_string());
    let trashed = files(&in_trash);
    let (here, there) = (view(), restarted(folder)?);
    tally.check(
        !dir.exists()
            && before.iter().all(|(name, file)| trashed.get(name) == Some(file))
            && trashed.len() == before.len() + 1
            && trashed.contains_key("trashed")
            && here == there
            && here.contains(&format!("trash {id} {}x{}", SIZE.0, SIZE.1))
            && !here.iter().any(|line| line.starts_with(&format!("timeline {id} ")))
            && store::storage() == (2, figure_with.1 - alone),
        &format!(
            "deleted, its folder is in Recon's trash whole, the same bytes and the moment it went: {:?}; it is off the timeline and in the trash's list, the storage figure is {:?} where it was {figure_with:?}, and a restart sees the same: {there:?}",
            names(&in_trash),
            store::storage()
        ),
    );
    crate::editor::editor_trash_rejoin(id)?;
    let (here, there) = (view(), restarted(folder)?);
    tally.check(
        files(&dir) == before
            && !in_trash.exists()
            && here == there
            && here.iter().any(|line| line.starts_with(&format!("timeline {id} ")))
            && store::storage() == figure_with,
        &format!(
            "brought back, it is the same folder byte for byte, on the timeline again with the storage figure as it was, and a restart sees the same: {:?}",
            names(&dir)
        ),
    );

    println!("=== a recording whose Recon was ended in the middle");
    let name = folder.display().to_string();
    let program = std::env::current_exe().map_err(|err| err.to_string())?;
    let mut child = Command::new(program)
        .args(["--video-document-child", &name, "record"])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|err| format!("this program started again: {err}"))?;
    let mut said = BufReader::new(child.stdout.take().ok_or("its output")?);
    let mut line = String::new();
    let cut = loop {
        line.clear();
        if said.read_line(&mut line).map_err(|err| err.to_string())? == 0 {
            return Err("the recording program ended before it began".to_string());
        }
        if let Some(id) = line.trim().strip_prefix("recording ") {
            break id.parse::<u64>().map_err(|err| err.to_string())?;
        }
    };
    let since = Instant::now();
    std::thread::sleep(Duration::from_secs(3));
    child.kill().map_err(|err| format!("ending it: {err}"))?;
    let ran = since.elapsed().as_secs_f64();
    let _ = child.wait();
    let cut_dir = store::folder(cut)?;
    let left = names(&cut_dir);
    tally.check(
        left.iter().any(|name| name == WORKING) && !left.iter().any(|name| name == "document.json"),
        &format!("ended {ran:.2} s in, as a crash would end it (real: the program was killed), it leaves its working file in its folder and no record: {left:?}"),
    );
    let there = restarted(folder)?;
    let recovered = store::read_record(&cut_dir)?;
    let kept = names(&cut_dir);
    let got = match recovered.source {
        SourceRecord::Recording {
            seconds,
            pictures,
            recovered,
            ..
        } => Some((seconds, pictures, recovered)),
        _ => None,
    };
    let owed = ran * 30.0;
    tally.check(
        kept == ["document.json", KEPT, "thumb.png"]
            && got.is_some_and(|(_, pictures, recovered)| {
                recovered && f64::from(pictures) >= owed - 45.0 && f64::from(pictures) <= owed + 15.0
            })
            && there
                .iter()
                .any(|line| line.starts_with(&format!("timeline {cut} ")) && line.contains("recovered=true")),
        &format!(
            "the next start proves it, keeps it and lists it, marked as recovered, with all but its last moments: its folder holds {kept:?}, its record says {got:?} as (seconds, pictures, recovered) for about {owed:.0} pictures recorded, a second and a half allowed; the start sees {:?}",
            there
                .iter()
                .filter(|line| line.starts_with(&format!("timeline {cut} ")))
                .collect::<Vec<_>>()
        ),
    );
    let once = files(&cut_dir);
    let second = restarted(folder)?;
    tally.check(
        files(&cut_dir) == once && second == there,
        "and a start after that finds it as the one before left it, byte for byte, and recovers nothing a second time",
    );

    println!("=== nothing kept");
    let scene = Scene::open()?;
    let (given_up, _) = recorded::prepare(scene.rect, false, Sounds::default(), Faults::default())
        .map_err(|refused| refused.to_string())?;
    let was_there = store::folder(given_up)?.is_dir();
    recorded::cancel()?;
    tally.check(
        was_there && !store::folder(given_up)?.exists(),
        "a selection given up before the release leaves no folder behind",
    );
    let (frameless, _) = recorded::prepare(
        scene.rect,
        false,
        Sounds::default(),
        Faults {
            withhold: Some(f64::INFINITY),
            ..Faults::default()
        },
    )
    .map_err(|refused| refused.to_string())?;
    engine().begin()?;
    let finished = recorded::finish(Duration::from_secs(30), || true).ok_or("it never ended")?;
    drop(scene);
    tally.check(
        finished.ended.why == Why::NoFrames
            && matches!(finished.document, Ok(None))
            && !store::folder(frameless)?.exists()
            && !crate::editor::editor_documents().iter().any(|d| d.id == frameless),
        &format!(
            "a recording that never got a frame (put in on purpose: the frames were withheld) ends with no folder and nothing on the timeline: {}",
            finished.ended.why
        ),
    );

    println!("=== a record without its recording");
    let orphan = crate::editor::issue_document_id();
    let mut record = recovered.clone();
    record.id = orphan;
    record.created_ms = orphan;
    store::write_record(&record)?;
    let alone = files(&store::folder(orphan)?);
    let there = restarted(folder)?;
    tally.check(
        !there.iter().any(|line| line.starts_with(&format!("timeline {orphan} ")))
            && files(&store::folder(orphan)?) == alone
            && alone.len() == 1,
        "a folder whose record says recording and whose file is gone is not listed, and is left as it is",
    );
    std::fs::remove_dir_all(store::folder(orphan)?).map_err(|err| err.to_string())?;

    // What is handed on to a Recon from before recordings: a picture and the recovered
    // recording among the documents, and a picture and a recording in the trash.
    crate::editor::editor_delete_document(pictures[1])?;
    crate::editor::editor_delete_document(id)?;
    println!("store written: {}", data.display());
    Ok(())
}

/// `--video-document-child <folder> <what>`.
pub fn child(folder: &Path, what: &str) -> i32 {
    match what {
        "list" => {
            store::set_root(root(folder));
            crate::editor::load_store();
            crate::editor::wait_store_loaded();
            let since = Instant::now();
            while recorded::recovering() && since.elapsed() < Duration::from_secs(120) {
                std::thread::sleep(Duration::from_millis(20));
            }
            for line in view() {
                println!("{line}");
            }
            println!("seen");
            0
        }
        "record" => {
            store::set_root(root(folder));
            let recording = || -> Result<(), String> {
                let mut scene = Scene::open()?;
                let (id, _) =
                    recorded::prepare(scene.rect, false, Sounds::default(), Faults::default())
                        .map_err(|refused| refused.to_string())?;
                scene.play(0.4);
                engine().begin()?;
                println!("recording {id}");
                scene.play(120.0);
                engine().stop();
                Ok(())
            };
            match recording() {
                Ok(()) => 0,
                Err(why) => {
                    println!("FAIL {why}");
                    1
                }
            }
        }
        "compat" => {
            let mut tally = Tally::default();
            if let Err(err) = compat(folder, &mut tally) {
                tally.check(false, &err);
            }
            tally.code()
        }
        other => {
            println!("FAIL no such part: {other}");
            1
        }
    }
}

/// This build on a store and a trash written by a Recon from before recordings: `folder`
/// stands in for the user's data, `Local\Recon` in it.
fn compat(folder: &Path, tally: &mut Tally) -> Result<(), String> {
    let recon = folder.join("Local").join("Recon");
    let root = recon.join("documents");
    store::set_root(root.clone());
    recorded::clear();
    let trash = store::trash_root()?;
    let tabs = std::fs::read(recon.join("tabs.json")).ok();
    let on_disk: Vec<u64> = store::folder_ids()
        .into_iter()
        .filter(|id| {
            let dir = root.join(id.to_string());
            dir.join("document.json").is_file() && dir.join("source.png").is_file()
        })
        .collect();
    crate::editor::load_store();
    crate::editor::wait_store_loaded();
    let listed: Vec<u64> = crate::editor::editor_documents()
        .iter()
        .filter(|d| !d.linked)
        .map(|d| d.id)
        .collect();
    tally.check(
        listed == on_disk && !listed.is_empty(),
        &format!(
            "every document the earlier Recon kept is on the timeline: {} listed for {} folders with a record and a picture",
            listed.len(),
            on_disk.len()
        ),
    );
    let mut wrong = Vec::new();
    let mut noted = 0;
    for id in &listed {
        let dir = root.join(id.to_string());
        let before = files(&dir);
        noted += usize::from(store::read_record(&dir).is_ok_and(|record| {
            record
                .notes
                .get("callouts")
                .and_then(|c| c.as_array())
                .is_some_and(|c| !c.is_empty())
        }));
        let step = (|| -> Result<(), String> {
            crate::editor::editor_show_document(*id).map_err(|err| format!("not opened: {err}"))?;
            crate::editor::editor_delete_document(*id)
                .map_err(|err| format!("not deleted: {err}"))?;
            if dir.exists() || !trash.join(id.to_string()).join("trashed").is_file() {
                return Err("deleted, it is not in the trash".to_string());
            }
            crate::editor::editor_trash_rejoin(*id)
                .map_err(|err| format!("not brought back: {err}"))?;
            crate::editor::editor_show_document(*id)
                .map_err(|err| format!("not opened again: {err}"))?;
            Ok(())
        })();
        match step {
            Err(err) => wrong.push(format!("{id}: {err}")),
            Ok(()) if files(&dir) != before => {
                wrong.push(format!("{id}: its folder is not what it was"))
            }
            Ok(()) => {}
        }
    }
    tally.check(
        wrong.is_empty(),
        &format!(
            "each of them opens, is deleted into the trash, is brought back and opens again, its folder the same bytes after as before; {noted} of the {} carry notes: {}",
            listed.len(),
            if wrong.is_empty() { "none went wrong".to_string() } else { wrong.join("; ") }
        ),
    );
    let trashed: Vec<u64> = crate::editor::editor_trash_documents()
        .iter()
        .map(|t| t.id)
        .collect();
    let mut wrong = Vec::new();
    for id in &trashed {
        let in_trash = trash.join(id.to_string());
        let mut before = files(&in_trash);
        before.remove("trashed");
        let step = (|| -> Result<(), String> {
            crate::editor::editor_trash_restore(*id)
                .map_err(|err| format!("not brought back: {err}"))?;
            if files(&root.join(id.to_string())) != before {
                return Err("brought back, its folder is not what it was".to_string());
            }
            crate::editor::editor_delete_document(*id)
                .map_err(|err| format!("not deleted again: {err}"))?;
            Ok(())
        })();
        let mut after = files(&in_trash);
        after.remove("trashed");
        match step {
            Err(err) => wrong.push(format!("{id}: {err}")),
            Ok(()) if after != before => wrong.push(format!(
                "{id}: in the trash again, its folder is not what it was"
            )),
            Ok(()) => {}
        }
    }
    tally.check(
        wrong.is_empty() && !trashed.is_empty(),
        &format!(
            "each of the {} it had deleted is in the trash's list, is brought back and shown, and is deleted again, the same bytes after as before: {}",
            trashed.len(),
            if wrong.is_empty() { "none went wrong".to_string() } else { wrong.join("; ") }
        ),
    );
    tally.check(
        std::fs::read(recon.join("tabs.json")).ok() == tabs && tabs.is_some(),
        &format!(
            "its tabs are not touched: the file is the same {} bytes",
            tabs.as_ref().map_or(0, Vec::len)
        ),
    );
    Ok(())
}
