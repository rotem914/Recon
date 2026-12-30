//! S5.5's gate, `--video-play <folder>`: recordings played in the web view itself, from the
//! address that serves them in slices, and the exact frame.
//!
//! A throwaway page (`editor/video-check.html`) plays the films this makes and says what it
//! saw: the time the player gives for the picture it shows, the number it reads in that
//! picture, its colours. Everything is judged here, against the file's own index, the picture
//! Windows decodes for that time, and the made picture's truth. Nothing of it is the product's:
//! the window, the page and the policy with the one address added exist in this run only.
//!
//! `--only frame,step` runs some of its sections; `--minutes 3` shortens the ten minutes of
//! moving about; `--films a.mp4;b.mp4` times a click and a drag on films from elsewhere too;
//! `--broken index`, `colour` or `slice` puts a fault in on purpose, and the checks must turn
//! red: the host one picture off, the still read as BT.601, an answer one byte short of what
//! it names.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::utils::config::Csp;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder};

use super::check::{write, Wanted};
use super::colour::{from_file, Nv12};
use super::judge::{rgb, Tally, Truth};
use super::kept::Working;
use super::media::Media;
use super::path::Shape;
use super::serve;
use super::still::{self, Index, SMOOTH};
use super::survive_check::killed;
use super::synthetic::{standing, GROUND};
use crate::measure::{counters, descendants};

/// What the page may load films from, and the page's own origin, the one that may read them.
const ADDRESS: &str = "http://video.localhost";
const PAGE: &str = "http://tauri.localhost";

/// The sections, in the order the page runs them.
const SECTIONS: [&str; 9] = [
    "policy", "autoplay", "plays", "frame", "step", "still", "timing", "swap", "memory",
];

/// How long the film over a gigabyte runs: 960x540 with its band of noise takes about 5 MB a
/// second.
const BIG_SECONDS: u32 = 240;
const GIGABYTE: u64 = 1 << 30;

/// How far a flat colour of the still may lie from the paused player's, of 255: S5.3's own
/// measure for a colour that came back from a file.
const COLOUR: f64 = 3.0;

/// What the memory may grow by between the second minute of moving about and the last, in
/// megabytes: this program, and the web view's programs together. A program that kept what it
/// served would grow by a thousand megabytes for every gigabyte.
const HOST_GROWS: f64 = 16.0;
const WEB_GROWS: f64 = 150.0;
/// And how much of either may follow the bytes served, in megabytes a gigabyte.
const FOLLOWS: f64 = 10.0;

/// What `--video-play` was asked for.
pub struct Asked {
    pub folder: PathBuf,
    only: Option<String>,
    minutes: f64,
    broken: Option<String>,
    films: Vec<PathBuf>,
    /// This program started again by the gate itself, with the content policy as it was
    /// before the player: its one line for the address taken out. The page has to be
    /// refused the address.
    policy_before: bool,
}

impl Asked {
    pub fn from(folder: String, value: impl Fn(&str) -> Option<String>) -> Asked {
        Asked {
            // Whole, since the web view wants its profile's folder named in full.
            folder: std::path::absolute(&folder).unwrap_or_else(|_| folder.into()),
            only: value("--only"),
            minutes: value("--minutes")
                .and_then(|text| text.parse().ok())
                .unwrap_or(10.0),
            broken: value("--broken"),
            films: value("--films")
                .map(|list| list.split(';').map(PathBuf::from).collect())
                .unwrap_or_default(),
            policy_before: std::env::args().any(|arg| arg == "--policy-before"),
        }
    }

    fn sections(&self) -> Vec<&'static str> {
        if self.policy_before {
            return vec!["policy"];
        }
        SECTIONS
            .into_iter()
            .filter(|section| {
                self.only
                    .as_ref()
                    .is_none_or(|only| only.split(',').any(|one| one == *section))
            })
            .collect()
    }

    fn broken(&self, how: &str) -> bool {
        self.broken.as_deref() == Some(how)
    }
}

/// What the number in a film's pictures does as the film goes on.
#[derive(Clone, Copy, PartialEq)]
enum Counts {
    /// It is the picture's own place in the film.
    Up,
    /// It counts for four seconds, stands for eight, and goes on (`synthetic::standing`).
    Stands,
    /// A film from elsewhere, which says no number.
    Unknown,
}

struct Film {
    id: u64,
    name: String,
    file: PathBuf,
    index: Index,
    /// The made picture it holds, and none for a film from elsewhere.
    truth: Option<Truth>,
    counts: Counts,
    rate: u32,
}

impl Film {
    /// The number picture `n` says.
    fn says(&self, n: usize) -> Option<u32> {
        match self.counts {
            Counts::Up => Some(n as u32),
            Counts::Stands => Some(standing(n as u32, self.rate)),
            Counts::Unknown => None,
        }
    }

    fn seconds(&self) -> f64 {
        let last = self.index.len() - 1;
        self.index.seconds(last) + 1.0 / f64::from(self.rate)
    }

    /// The last row's three places, in the file's pixels: the middle of the bottom left
    /// corner, the ground between the two, the middle of the bottom right corner.
    fn last_row(&self) -> Option<[u32; 3]> {
        let (layout, across, _) = self.truth.as_ref()?.laid_out();
        let middle = |n: usize| {
            ((f64::from(layout.corners[n].x + layout.corners[n].width / 2) + 0.5) * across) as u32
        };
        Some([middle(2), self.index.width / 2, middle(3)])
    }

    /// A small square where four flat colours meet, for holding a still's colours between
    /// pixels against the player's. None where the file's picture is not the area's own.
    fn crop(&self) -> Option<[u32; 4]> {
        let truth = self.truth.as_ref()?;
        let (_, across, down) = truth.laid_out();
        let patch = truth.patches().get(5)?;
        (across == 1.0 && down == 1.0).then(|| [patch.x - 16, patch.y + patch.height - 16, 32, 32])
    }

    /// What the page is told of it.
    fn told(&self) -> Value {
        let layout = self.truth.as_ref().map(|truth| {
            let (layout, across, down) = truth.laid_out();
            let ((x, y), unit) = layout.number_cells();
            json!({
                "cells": { "x": x, "y": y, "unit": unit, "across": across, "down": down },
                "patches": truth.patches().iter().map(|patch| {
                    let (x, y, width, height) = truth.middle(patch);
                    [x, y, width, height]
                }).collect::<Vec<_>>(),
            })
        });
        json!({
            "id": self.id,
            "name": self.name,
            // Where the page plays it from: the number, and the file's version as it is now.
            "address": serve::address(self.id, &self.file).ok(),
            "width": self.index.width,
            "height": self.index.height,
            "seconds": self.seconds(),
            "times": (0..self.index.len()).map(|n| self.index.seconds(n)).collect::<Vec<_>>(),
            "keys": self.index.keys(),
            "cells": layout.as_ref().map(|layout| layout["cells"].clone()),
            "patches": layout.as_ref().map(|layout| layout["patches"].clone()),
            "last": self.last_row(),
            "crop": self.crop(),
        })
    }
}

/// What the page read off the player for one picture.
#[derive(Deserialize)]
struct Seen {
    size: [u32; 2],
    counter: Option<u32>,
    patches: Vec<[f64; 3]>,
    last: Vec<[f64; 3]>,
    crop: Option<Vec<u8>>,
}

/// Everything the looks at one film in one section came to.
#[derive(Default)]
struct Looks {
    count: u32,
    agree: u32,
    disagreed: Option<String>,
    /// The furthest the page's time lay from the file's own, in seconds.
    off: f64,
    asked: u32,
    shows_asked: u32,
    elsewhere: Option<String>,
    still_from_player: f64,
    player_from_truth: f64,
    still_from_truth: f64,
    last_row_player: f64,
    last_row_still: f64,
    sizes_right: u32,
    /// How many squares between colours were held against the player, and how far the still
    /// lay from them on average, weighed as a player weighs and taking each block's own.
    crops: u32,
    weighed: f64,
    blocks: f64,
    /// The most pictures the reader decoded on the way to one.
    decoded_most: usize,
}

/// One picture decoded for the page's time.
struct Made {
    held: Nv12,
    rgba: Vec<u8>,
    /// How many pictures were decoded on the way to it.
    decoded: usize,
}

/// What the thread that decodes is asked for: a picture to judge a look by, or a still made
/// the way "annotate this frame" will make it, and how long that took in milliseconds.
enum Job {
    Look {
        film: usize,
        n: usize,
        reply: mpsc::Sender<Result<Made, String>>,
    },
    Still {
        film: usize,
        n: usize,
        reply: mpsc::Sender<Result<(still::Still, f64), String>>,
    },
}

/// Both programs' memory at one moment of the moving about.
#[derive(Clone, Copy)]
struct Memory {
    at: f64,
    host: f64,
    web: f64,
    processes: usize,
    served: u64,
}

struct Gate {
    asked: Asked,
    sections: Vec<&'static str>,
    films: Vec<Film>,
    tally: Mutex<Tally>,
    looks: Mutex<BTreeMap<(String, u64), Looks>>,
    stills: Mutex<mpsc::Sender<Job>>,
    served: AtomicU64,
    answered: AtomicU64,
    unranged: AtomicU64,
    largest: AtomicU64,
    first: Mutex<Vec<String>>,
    moving: AtomicBool,
    memory: Mutex<Vec<Memory>>,
    heard: Mutex<Instant>,
}

static GATE: OnceLock<Gate> = OnceLock::new();

fn gate() -> &'static Gate {
    GATE.get().expect("the gate is made before its window")
}

impl Gate {
    fn check(&self, holds: bool, what: &str) {
        if let Ok(mut tally) = self.tally.lock() {
            tally.check(holds, what);
        }
    }

    fn hear(&self) {
        if let Ok(mut heard) = self.heard.lock() {
            *heard = Instant::now();
        }
    }

    fn film(&self, id: u64) -> Result<(usize, &Film), String> {
        self.films
            .iter()
            .enumerate()
            .find(|(_, film)| film.id == id)
            .ok_or_else(|| format!("the page named film {id}, which there is none of"))
    }

    fn named(&self, name: &str) -> Option<u64> {
        self.films
            .iter()
            .find(|film| film.name == name)
            .map(|film| film.id)
    }

    /// Hands a job to the thread that holds Windows' media parts and waits for its answer.
    fn decoded<T>(
        &self,
        job: impl FnOnce(mpsc::Sender<Result<T, String>>) -> Job,
    ) -> Result<T, String> {
        let (reply, made) = mpsc::channel();
        self.stills
            .lock()
            .map_err(|_| "the still's thread".to_string())?
            .send(job(reply))
            .map_err(|_| "the still's thread has ended".to_string())?;
        made.recv()
            .map_err(|_| "the still's thread ended in the middle".to_string())?
    }
}

/// The furthest any of three numbers stands from its own.
fn apart(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|n| (a[n] - b[n]).abs()).fold(0.0, f64::max)
}

fn colour((r, g, b): (u8, u8, u8)) -> [f64; 3] {
    [f64::from(r), f64::from(g), f64::from(b)]
}

/// What a still shows on average over a rectangle.
fn average(rgba: &[u8], wide: u32, (x, y, width, height): (u32, u32, u32, u32)) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for row in y..y + height {
        for column in x..x + width {
            let at = (row as usize * wide as usize + column as usize) * 4;
            for (n, one) in sum.iter_mut().enumerate() {
                *one += f64::from(rgba[at + n]);
            }
        }
    }
    sum.map(|one| one / (f64::from(width) * f64::from(height)))
}

/// A colour read by BT.601's weights, which no recording is written in: the fault of
/// `--broken colour`.
fn as_bt_601((y, cb, cr): (f64, f64, f64)) -> (f64, f64, f64) {
    let light = (y - 16.0) * 255.0 / 219.0;
    let r = light + 2.0 * (1.0 - 0.299) * (cr - 128.0) * 255.0 / 224.0;
    let b = light + 2.0 * (1.0 - 0.114) * (cb - 128.0) * 255.0 / 224.0;
    (r, (light - 0.299 * r - 0.114 * b) / 0.587, b)
}

fn median(some: &mut [f64]) -> f64 {
    some.sort_by(f64::total_cmp);
    some.get(some.len() / 2).copied().unwrap_or(f64::NAN)
}

// ---------- the films ----------

fn megabytes(file: &Path) -> f64 {
    std::fs::metadata(file).map_or(0.0, |facts| facts.len() as f64 / 1e6)
}

/// A film of the made source, written through the way a recording goes, or kept from an
/// earlier run when it holds as many pictures as this one would write. A run whose films
/// are all to be this build's own is given a folder that has none.
fn made(
    asked: &Asked,
    name: &str,
    tally: &mut Tally,
) -> Result<(PathBuf, (u32, u32), Counts), String> {
    let file = asked.folder.join(format!("{name}.mp4"));
    let plain = |area, seconds| Wanted {
        seconds,
        ..Wanted::plain(file.clone(), area)
    };
    let (wanted, counts) = match name {
        "plain-1080" => (plain((1920, 1080), 20), Counts::Up),
        "plain-540" => (plain((960, 540), 12), Counts::Up),
        "whole" => (plain((5120, 1440), 20), Counts::Up),
        "still-1080" => (
            Wanted {
                still: true,
                ..plain((1920, 1080), 16)
            },
            Counts::Stands,
        ),
        "big" => (
            Wanted {
                noisy: true,
                ..plain((960, 540), BIG_SECONDS)
            },
            Counts::Up,
        ),
        other => return Err(format!("no film is called {other}")),
    };
    let pictures = (wanted.seconds * Shape::of(wanted.area.0, wanted.area.1).rate) as usize;
    if Index::of(&file).is_ok_and(|index| index.len() == pictures) {
        println!(
            "{name}: kept from an earlier run, {:.1} MB",
            megabytes(&file)
        );
    } else {
        println!("=== {name}");
        write(&wanted, tally)?;
    }
    Ok((file, wanted.area, counts))
}

/// S5.4's file: a recording ended by force eight seconds in, its working file proved and
/// kept, as at the start after a crash.
fn recovered(asked: &Asked) -> Result<PathBuf, String> {
    let kept = asked.folder.join("recovered.mp4");
    if Index::of(&kept).is_ok_and(|index| index.len() > 150) {
        println!(
            "recovered: kept from an earlier run, {:.1} MB",
            megabytes(&kept)
        );
        return Ok(kept);
    }
    println!("=== recovered");
    let working = asked.folder.join("recovered.part.mp4");
    let ran = killed(&working, &["--direct"], 8.0, false)?;
    let found = Working::open(&working)?.proved(&working)?;
    let unfinished = asked.folder.join("recovered.tmp.mp4");
    let written = found.keep(&working, &unfinished)?;
    std::fs::rename(&unfinished, &kept).map_err(|err| format!("the kept file named: {err}"))?;
    let _ = std::fs::remove_file(&working);
    println!(
        "a recording ended by force {ran:.1} s in, proved and kept: {} pictures, {:.2} s",
        written.pictures,
        found.seconds()
    );
    Ok(kept)
}

/// Which films a run's sections play.
fn wanted_films(sections: &[&str]) -> Vec<&'static str> {
    let has = |section: &str| sections.contains(&section);
    let mut names = Vec::new();
    let mut want = |name: &'static str| {
        if !names.contains(&name) {
            names.push(name);
        }
    };
    if has("policy") || has("autoplay") || has("frame") {
        want("plain-540");
    }
    if has("frame") || has("still") || has("timing") || has("swap") {
        want("plain-1080");
    }
    if has("frame") || has("still") || has("timing") {
        want("whole");
    }
    if has("frame") || has("step") || has("swap") {
        want("still-1080");
    }
    if has("frame") {
        want("recovered");
    }
    if has("plays") || has("timing") || has("memory") {
        want("big");
    }
    if has("swap") {
        want("swapped");
    }
    names
}

fn films(asked: &Asked, sections: &[&str], tally: &mut Tally) -> Result<Vec<Film>, String> {
    let mut films = Vec::new();
    for name in wanted_films(sections) {
        let (file, area, counts) = match name {
            "recovered" => (recovered(asked)?, (1920, 1080), Counts::Up),
            // The film whose bytes change in the middle of the run: a copy, made anew.
            "swapped" => {
                let file = asked.folder.join("swapped.mp4");
                std::fs::copy(asked.folder.join("plain-1080.mp4"), &file)
                    .map_err(|err| format!("the film to be swapped: {err}"))?;
                (file, (1920, 1080), Counts::Up)
            }
            name => made(asked, name, tally)?,
        };
        let index = Index::of(&file)?;
        films.push(Film {
            id: films.len() as u64 + 1,
            name: name.to_string(),
            truth: Truth::of(area, (index.width, index.height)),
            rate: Shape::of(area.0, area.1).rate,
            file,
            index,
            counts,
        });
    }
    if sections.contains(&"timing") {
        for file in &asked.films {
            let index = Index::of(file)?;
            films.push(Film {
                id: films.len() as u64 + 1,
                name: file
                    .file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
                truth: None,
                // Said for the film's length alone: the last picture lasts as long as the first.
                rate: (1.0 / index.seconds(1.min(index.len() - 1)).max(1e-3)).round() as u32,
                file: file.clone(),
                index,
                counts: Counts::Unknown,
            });
        }
    }
    Ok(films)
}

// ---------- the run ----------

/// `--video-play <folder>`.
pub fn run(asked: Asked) -> i32 {
    let mut tally = Tally::default();
    let sections = asked.sections();
    let ready = std::fs::create_dir_all(&asked.folder)
        .map_err(|err| format!("{}: {err}", asked.folder.display()))
        .and_then(|()| films(&asked, &sections, &mut tally));
    let films = match ready {
        Ok(films) => films,
        Err(err) => {
            tally.check(false, &err);
            return tally.code();
        }
    };
    if let Some(broken) = &asked.broken {
        println!("a fault is put in on purpose: {broken}");
    }
    if !asked.policy_before && sections.contains(&"policy") {
        as_it_was(&asked, &mut tally);
    }

    let (jobs, taken) = mpsc::channel::<Job>();
    let _ = GATE.set(Gate {
        sections,
        films,
        tally: Mutex::new(tally),
        looks: Mutex::new(BTreeMap::new()),
        stills: Mutex::new(jobs),
        served: AtomicU64::new(0),
        answered: AtomicU64::new(0),
        unranged: AtomicU64::new(0),
        largest: AtomicU64::new(0),
        first: Mutex::new(Vec::new()),
        moving: AtomicBool::new(false),
        memory: Mutex::new(Vec::new()),
        heard: Mutex::new(Instant::now()),
        asked,
    });
    std::thread::spawn(move || stills(taken));
    // A page that says nothing for three minutes has stopped, and the run with it.
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        let quiet = gate()
            .heard
            .lock()
            .map_or(Duration::ZERO, |heard| heard.elapsed());
        if quiet > Duration::from_secs(180) {
            println!("FAIL the page said nothing for three minutes; the run is ended");
            std::process::exit(1);
        }
    });

    // The policy has had its one line for the address since the player (S5.10). The run
    // that has to be refused takes the line out again, in that run only.
    let mut context = tauri::generate_context!();
    let Some(Csp::Policy(today)) = context.config().app.security.csp.clone() else {
        println!("FAIL the content policy is not one line of text any more");
        return 1;
    };
    let line = format!("media-src {ADDRESS}; ");
    if !today.contains(&line) {
        println!("FAIL the content policy has no media-src {ADDRESS} in it");
        return 1;
    }
    if gate().asked.policy_before {
        context.config_mut().app.security.csp = Some(Csp::Policy(today.replace(&line, "")));
        println!("taken out for this run: media-src {ADDRESS}");
    } else {
        println!("the policy as it is: {today}");
    }

    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            play_plan,
            play_say,
            play_seen,
            play_still,
            play_report,
            play_swap,
            play_done
        ])
        .register_asynchronous_uri_scheme_protocol(serve::NAME, |_ctx, request, responder| {
            // Each on a thread of its own: it reads the disk.
            std::thread::spawn(move || responder.respond(served(&request)));
        })
        .setup(|app| {
            let gate = gate();
            WebviewWindowBuilder::new(app, "play", WebviewUrl::App("video-check.html".into()))
                .title("Recon, S5.5: playing and the exact frame")
                .inner_size(1000.0, 720.0)
                .focused(false)
                // A profile of its own, so it shares no browser with a Recon that is open.
                .data_directory(gate.asked.folder.join("webview"))
                .build()?;
            Ok(())
        })
        .build(context);
    match app {
        Ok(app) => {
            app.run(|_app, _event| {});
            0
        }
        Err(err) => {
            println!("FAIL the web view could not be built: {err}");
            1
        }
    }
}

/// This program started again with the policy as it was before the player, its one line
/// taken out: the page must be refused the address, or that line is not what lets it in.
fn as_it_was(asked: &Asked, tally: &mut Tally) {
    let said = std::env::current_exe()
        .map_err(|err| err.to_string())
        .and_then(|program| {
            Command::new(program)
                .arg("--video-play")
                .arg(&asked.folder)
                .arg("--policy-before")
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|err| format!("this program started again: {err}"))
        })
        .and_then(|mut child| {
            let lines = BufReader::new(child.stdout.take().ok_or("its output")?);
            // Read to its end, so it is never left writing to nobody.
            let said = lines
                .lines()
                .map_while(Result::ok)
                .filter(|line| line.starts_with("with the policy as it was"))
                .last();
            let _ = child.wait();
            said.ok_or_else(|| "it ended without saying what the page met".to_string())
        });
    match said {
        Ok(line) => tally.check(
            line.contains("error") && line.contains("media-src"),
            &format!("{line}, so the page is refused the address"),
        ),
        Err(err) => tally.check(false, &format!("with the policy as it was: {err}")),
    }
}

/// One request answered, and counted.
fn served(request: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    let gate = gate();
    let mut answer = serve::answer(
        request,
        |number| {
            gate.films
                .iter()
                .find(|film| film.id == number)
                .map(|film| film.file.clone())
        },
        PAGE,
    );
    let range = request
        .headers()
        .get("range")
        .and_then(|value| value.to_str().ok());
    let length = answer.body().len() as u64;
    gate.answered.fetch_add(1, Ordering::SeqCst);
    gate.served.fetch_add(length, Ordering::SeqCst);
    gate.largest.fetch_max(length, Ordering::SeqCst);
    if range.is_none() {
        gate.unranged.fetch_add(1, Ordering::SeqCst);
    }
    if let Ok(mut first) = gate.first.lock() {
        if first.len() < 8 {
            first.push(format!(
                "{} asked {} and got {} {}",
                request.uri().path(),
                range.unwrap_or("no range"),
                answer.status().as_u16(),
                answer
                    .headers()
                    .get("Content-Range")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or_default()
            ));
        }
    }
    if gate.asked.broken("slice") && answer.status() == 206 {
        answer.body_mut().pop();
    }
    answer
}

/// The thread that decodes: Windows' media parts stay on the thread that started them.
fn stills(jobs: mpsc::Receiver<Job>) {
    let media = Media::start().map_err(|why| why.to_string());
    let gate = gate();
    for job in jobs {
        let since = Instant::now();
        match job {
            Job::Look { film, n, reply } => {
                let film = &gate.films[film];
                let made = media.as_ref().map_err(String::clone).and_then(|media| {
                    let (held, decoded) = still::held(media, &film.file, &film.index, n)?;
                    let rgba = if gate.asked.broken("colour") {
                        held.rgba(as_bt_601, SMOOTH)
                    } else {
                        held.rgba(from_file, SMOOTH)
                    };
                    Ok(Made {
                        held,
                        rgba,
                        decoded,
                    })
                });
                let _ = reply.send(made);
            }
            Job::Still { film, n, reply } => {
                let film = &gate.films[film];
                let made = media
                    .as_ref()
                    .map_err(String::clone)
                    .and_then(|media| still::still(media, &film.file, &film.index, n))
                    .map(|still| (still, since.elapsed().as_secs_f64() * 1000.0));
                let _ = reply.send(made);
            }
        }
    }
}

// ---------- what the page calls ----------

#[tauri::command]
fn play_plan() -> Value {
    let gate = gate();
    gate.hear();
    let named = |name: &str| gate.named(name);
    let several = |names: &[&str]| {
        names
            .iter()
            .filter_map(|name| named(name))
            .collect::<Vec<_>>()
    };
    let mut timing = several(&["plain-1080", "whole", "big"]);
    timing.extend(
        gate.films
            .iter()
            .filter(|film| film.counts == Counts::Unknown)
            .map(|film| film.id),
    );
    json!({
        "sections": gate.sections,
        "minutes": gate.asked.minutes,
        "films": gate.films.iter().map(Film::told).collect::<Vec<_>>(),
        "uses": {
            "policy": named("plain-540"),
            "autoplay": named("plain-540"),
            "plays": named("big"),
            "frame": several(&["plain-1080", "plain-540", "whole", "recovered", "still-1080"]),
            "step": named("still-1080"),
            // The picture stands still from 119 on: twenty steps from here cross into it.
            "step_from": 105,
            "still": several(&["plain-1080", "whole"]),
            "timing": timing,
            "swap": { "film": named("swapped"), "at": 10.0 },
            "memory": named("big"),
        },
    })
}

#[tauri::command]
fn play_say(line: String) {
    gate().hear();
    println!("the page: {line}");
}

/// One picture the page looked at, held against the file's index and the still.
#[tauri::command(async)]
fn play_seen(
    film: u64,
    section: String,
    asked: Option<f64>,
    time: f64,
    seen: Seen,
) -> Result<(), String> {
    let gate = gate();
    gate.hear();
    let (at, film) = gate.film(film)?;
    let (mut n, off) = film.index.nearest(time);
    if gate.asked.broken("index") {
        n = (n + 1).min(film.index.len() - 1);
    }
    let made = gate.decoded(|reply| Job::Look { film: at, n, reply })?;
    let mut all = gate.looks.lock().map_err(|_| "the looks".to_string())?;
    let looks = all.entry((section, film.id)).or_default();
    looks.count += 1;
    looks.off = looks.off.max(off.abs());
    looks.decoded_most = looks.decoded_most.max(made.decoded);
    if let Some(asked) = asked {
        looks.asked += 1;
        let lies_in = film.index.showing(asked);
        if lies_in == n {
            looks.shows_asked += 1;
        } else {
            looks.elsewhere.get_or_insert(format!(
                "a place at {asked:.4} s lies in picture {lies_in} and the player showed {n}"
            ));
        }
    }
    looks.sizes_right += u32::from(seen.size == [film.index.width, film.index.height]);
    let Some(truth) = &film.truth else {
        return Ok(());
    };
    let (still_says, wanted) = (truth.number(&made.held), film.says(n));
    if seen.counter == still_says && still_says == wanted {
        looks.agree += 1;
    } else {
        looks.disagreed.get_or_insert(format!(
            "at {time:.6} s the index says picture {n}, which should say {wanted:?}; the still says {still_says:?} and the player's picture {:?}",
            seen.counter
        ));
    }
    let wide = made.held.width;
    for (patch, player) in truth.patches().iter().zip(&seen.patches) {
        let still = average(&made.rgba, wide, truth.middle(patch));
        let its = colour(rgb(patch.bgr));
        looks.still_from_player = looks.still_from_player.max(apart(still, *player));
        looks.player_from_truth = looks.player_from_truth.max(apart(*player, its));
        looks.still_from_truth = looks.still_from_truth.max(apart(still, its));
    }
    if let Some(places) = film.last_row() {
        let (layout, _, _) = truth.laid_out();
        let colours = [
            colour(rgb(layout.corners[2].bgr)),
            colour(rgb(GROUND)),
            colour(rgb(layout.corners[3].bgr)),
        ];
        let row = made.held.height - 1;
        for (n, &place) in places.iter().enumerate() {
            let still = average(&made.rgba, wide, (place.saturating_sub(4), row, 8, 1));
            looks.last_row_still = looks.last_row_still.max(apart(still, colours[n]));
            let player = seen.last.get(n).copied().unwrap_or([f64::INFINITY; 3]);
            looks.last_row_player = looks.last_row_player.max(apart(player, colours[n]));
        }
    }
    if let (Some(crop), Some([x, y, width, height])) = (&seen.crop, film.crop()) {
        if crop.len() == (width * height * 4) as usize {
            let other = made.held.rgba(from_file, !SMOOTH);
            let far = |rgba: &[u8]| {
                let mut sum = 0.0;
                for row in 0..height {
                    for column in 0..width {
                        let there =
                            ((y + row) as usize * wide as usize + (x + column) as usize) * 4;
                        let here = ((row * width + column) * 4) as usize;
                        for n in 0..3 {
                            sum += f64::from(rgba[there + n].abs_diff(crop[here + n]));
                        }
                    }
                }
                sum / f64::from(width * height * 3)
            };
            let (as_made, as_other) = (far(&made.rgba), far(&other));
            looks.crops += 1;
            looks.weighed += if SMOOTH { as_made } else { as_other };
            looks.blocks += if SMOOTH { as_other } else { as_made };
        }
    }
    Ok(())
}

/// "This frame", timed: the page's time to a still in this program's memory.
#[tauri::command(async)]
fn play_still(film: u64, time: f64) -> Result<Value, String> {
    let gate = gate();
    gate.hear();
    let (at, film) = gate.film(film)?;
    let (n, _) = film.index.nearest(time);
    let (still, ms) = gate.decoded(|reply| Job::Still { film: at, n, reply })?;
    Ok(json!({
        "shown": n,
        // How many pictures lie between it and the last one a player can start from.
        "decoded": n - film.index.key_before(n) + 1,
        "host_ms": ms,
        "size": [still.width, still.height],
        "bytes": still.rgba.len(),
    }))
}

/// The film behind a number changed for another, as a rename changes it. Says the address the
/// film has now.
#[tauri::command(async)]
fn play_swap() -> Result<String, String> {
    let gate = gate();
    gate.hear();
    let folder = &gate.asked.folder;
    let (next, swapped) = (folder.join("swapped.next.mp4"), folder.join("swapped.mp4"));
    std::fs::copy(folder.join("still-1080.mp4"), &next)
        .and_then(|_| std::fs::rename(&next, &swapped))
        .map_err(|err| format!("the film swapped: {err}"))?;
    serve::address(gate.named("swapped").ok_or("no film to swap")?, &swapped)
}

#[tauri::command(async)]
fn play_report(app: AppHandle, section: String, said: Value) {
    let gate = gate();
    gate.hear();
    match section.as_str() {
        "policy" => policy(&app, &said),
        "autoplay" => println!(
            "measured, as this window is built: with no press, a film with its sound {}, a muted one {}, and a sound context is {}; the page had {}been pressed and was {}",
            said["with_sound"].as_str().unwrap_or("said nothing"),
            said["muted"].as_str().unwrap_or("said nothing"),
            said["context"].as_str().unwrap_or("unknown"),
            if said["pressed"].as_bool() == Some(true) { "" } else { "not " },
            said["visible"].as_str().unwrap_or("unknown"),
        ),
        "plays" => plays(gate, &said),
        "replayed" => replayed(gate, &said),
        "step" => step(gate, &said),
        "still" => still_time(gate, &said),
        "timing" => timing(gate, &said),
        "swap" => swap(gate, &said),
        "memory" => memory(gate, &said),
        "look-missed" => gate.check(
            false,
            &format!("no picture came for a place the page moved to: {said}"),
        ),
        _ => gate.check(false, &format!("the page: {section}: {said}")),
    }
}

/// Ends the run. On a desktop nobody sees the window's loop does not always end when asked
/// to, and a run that never ends holds up whoever waits for it: so it is asked, and three
/// seconds later the program ends whatever the loop did.
fn leave(app: &AppHandle, code: i32) {
    app.exit(code);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        std::process::exit(code);
    });
}

fn policy(app: &AppHandle, said: &Value) {
    let gate = gate();
    let outcome = said["outcome"].as_str().unwrap_or("said nothing");
    let violated: Vec<&str> = said["violated"]
        .as_array()
        .map(|all| all.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if gate.asked.policy_before {
        println!(
            "with the policy as it was before the player, its line taken out, the film ends in {outcome}, refused under {}",
            if violated.is_empty() {
                "nothing".to_string()
            } else {
                violated.join(", ")
            }
        );
        return leave(app, 0);
    }
    gate.check(
        outcome == "loaded" && violated.is_empty(),
        &format!(
            "with media-src {ADDRESS} in the policy and nothing else added, the film is {outcome} and nothing is refused{}",
            if violated.is_empty() {
                String::new()
            } else {
                format!(": {}", violated.join(", "))
            }
        ),
    );
}

fn film_of<'a>(gate: &'a Gate, said: &Value) -> Option<&'a Film> {
    gate.film(said["film"].as_u64()?).ok().map(|(_, film)| film)
}

fn numbers(list: &Value) -> Vec<f64> {
    list.as_array()
        .map(|all| all.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

/// The pictures a stretch of playing showed: how many, how many came out of their turn, and
/// how many the player passed over.
fn in_turn(index: &Index, times: &[f64]) -> (usize, usize, usize) {
    let shown: Vec<usize> = times.iter().map(|&time| index.nearest(time).0).collect();
    let (mut out_of_turn, mut passed) = (0, 0);
    for pair in shown.windows(2) {
        if pair[1] <= pair[0] {
            out_of_turn += 1;
        } else {
            passed += pair[1] - pair[0] - 1;
        }
    }
    (shown.len(), out_of_turn, passed)
}

/// One stretch of playing, judged: at least seven of every ten pictures of that time shown,
/// each after the one before.
fn played(film: &Film, what: &str, run: &Value) -> (bool, String) {
    let times = numbers(&run["times"]);
    let seconds = run["seconds"].as_f64().unwrap_or(0.0);
    let (shown, out_of_turn, passed) = in_turn(&film.index, &times);
    let due = seconds * f64::from(film.rate);
    (
        run["refused"].is_null() && out_of_turn == 0 && shown as f64 >= 0.7 * due,
        format!(
            "{what}: {shown} pictures in {seconds:.2} s, each after the one before{}; {passed} passed over{}",
            if out_of_turn == 0 {
                String::new()
            } else {
                format!(" but {out_of_turn}")
            },
            match run["refused"].as_str() {
                Some(why) => format!("; the player refused to play: {why}"),
                None => String::new(),
            }
        ),
    )
}

fn plays(gate: &Gate, said: &Value) {
    let Some(film) = film_of(gate, said) else {
        return gate.check(false, "the film over a gigabyte was not named");
    };
    let bytes = std::fs::metadata(&film.file).map_or(0, |facts| facts.len());
    let size = [said["size"][0].as_u64(), said["size"][1].as_u64()];
    let duration = said["duration"].as_f64().unwrap_or(0.0);
    gate.check(
        bytes > GIGABYTE
            && size == [Some(u64::from(film.index.width)), Some(u64::from(film.index.height))]
            && (duration - film.seconds()).abs() < 0.1,
        &format!(
            "a film over a gigabyte opens from the address: {:.2} GB, {}x{}, {duration:.2} s for the file's {:.2}",
            bytes as f64 / GIGABYTE as f64,
            film.index.width,
            film.index.height,
            film.seconds()
        ),
    );
    for (run, where_) in said["runs"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(["near its start", "past the gigabyte"])
    {
        let from = run["from"].as_f64().unwrap_or(0.0);
        let (holds, what) = played(film, &format!("it plays {where_}, from {from:.1} s"), run);
        gate.check(holds, &what);
        // A click at every whole second of the film, on the film's own clock.
        let ended = run["ended_at"].as_f64().unwrap_or(from);
        let due = ((from.ceil() as i64)..=(ended - 0.2).floor() as i64).count();
        let late: Vec<f64> = numbers(&run["clicks"])
            .iter()
            .map(|click| (click - click.round()) * 1000.0)
            .collect();
        let (least, most) = late
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), &one| {
                (least.min(one), most.max(one))
            });
        gate.check(
            !late.is_empty() && late.len().abs_diff(due) <= 1 && least.abs().max(most.abs()) <= 100.0,
            &format!(
                "its sound plays in step there: {} clicks heard for {due} flashes, each from {least:.0} to {most:.0} ms after its flash's own time, a tenth of a second allowed; the sound context was {} and the loudest sample {:.2}",
                late.len(),
                said["context"].as_str().unwrap_or("unknown"),
                said["loudest"].as_f64().unwrap_or(0.0)
            ),
        );
    }
}

fn replayed(gate: &Gate, said: &Value) {
    let Some(film) = film_of(gate, said) else {
        return gate.check(false, "a film replayed was not named");
    };
    let (holds, what) = played(
        film,
        &format!("{} plays in the web view", film.name),
        &said["played"],
    );
    gate.check(holds, &what);
    let exact = said["exact"].as_array().cloned().unwrap_or_default();
    let landed = exact
        .iter()
        .filter(|one| {
            one["time"]
                .as_f64()
                .is_some_and(|time| Some(film.index.nearest(time).0 as u64) == one["n"].as_u64())
        })
        .count();
    println!(
        "measured, {}: moved to a picture's own time to the last digit, the player shows that picture in {landed} of {}; its length reads {:.3} s for the pictures' {:.3}",
        film.name,
        exact.len(),
        said["duration"].as_f64().unwrap_or(0.0),
        film.seconds()
    );
}

fn step(gate: &Gate, said: &Value) {
    let Some(film) = film_of(gate, said) else {
        return gate.check(false, "the film stepped through was not named");
    };
    let mut lines = Vec::new();
    let mut holds = true;
    let mut stood = 0;
    for way in ["forward", "back"] {
        let steps = said[way].as_array().cloned().unwrap_or_default();
        let mut took: Vec<f64> = steps.iter().filter_map(|one| one["ms"].as_f64()).collect();
        let landed = steps
            .iter()
            .filter(|one| {
                let n = one["n"].as_u64().unwrap_or(u64::MAX) as usize;
                n < film.index.len()
                    && one["time"]
                        .as_f64()
                        .is_some_and(|time| film.index.nearest(time).0 == n)
                    && one["counter"].as_u64() == film.says(n).map(u64::from)
            })
            .count();
        stood += steps
            .windows(2)
            .filter(|pair| pair[0]["counter"] == pair[1]["counter"] && pair[0]["n"] != pair[1]["n"])
            .count();
        holds &= landed == steps.len() && steps.len() == 20;
        lines.push(format!(
            "{way} {landed} of {} land on the very next picture and say its number, {:.0} ms a step",
            steps.len(),
            median(&mut took)
        ));
    }
    gate.check(
        holds && stood >= 8,
        &format!(
            "a step at a time, a millisecond past each picture's own time: {}; across the still stretch the number stood while the place moved on {stood} times",
            lines.join("; ")
        ),
    );
}

fn still_time(gate: &Gate, said: &Value) {
    let Some(film) = film_of(gate, said) else {
        return gate.check(false, "the film a still was taken of was not named");
    };
    let took = said["took"].as_array().cloned().unwrap_or_default();
    let right = took.iter().filter(|one| one["n"] == one["shown"]).count();
    gate.check(
        right == took.len() && !took.is_empty(),
        &format!(
            "{}: \"this frame\" is the frame on screen: the picture the host decodes for the page's time is the one the page moved to, {right} of {}",
            film.name,
            took.len()
        ),
    );
    for after in [0, 75, 149] {
        let these: Vec<&Value> = took.iter().filter(|one| one["after"] == after).collect();
        let of = |what: &str| {
            let mut all: Vec<f64> = these.iter().filter_map(|one| one[what].as_f64()).collect();
            median(&mut all)
        };
        println!(
            "measured, {} at {}x{}, a {} build: from \"this frame\" to a still of a picture {after} after the last one a player can start from, {:.0} ms in this program and {:.0} ms as the page waits; {:.0} pictures decoded on the way",
            film.name,
            film.index.width,
            film.index.height,
            if cfg!(debug_assertions) { "debug" } else { "release" },
            of("host_ms"),
            of("page_ms"),
            of("decoded")
        );
    }
}

fn timing(gate: &Gate, said: &Value) {
    let Some(film) = film_of(gate, said) else {
        return gate.check(false, "the film timed was not named");
    };
    let clicks = said["clicks"].as_array().cloned().unwrap_or_default();
    let missed = clicks.iter().filter(|one| one["ms"].is_null()).count();
    let mut by_place: BTreeMap<u64, Vec<f64>> = BTreeMap::new();
    for one in &clicks {
        if let (Some(after), Some(ms)) = (one["after"].as_u64(), one["ms"].as_f64()) {
            by_place.entry(after).or_default().push(ms);
        }
    }
    let worst = by_place.values().flatten().copied().fold(0.0, f64::max);
    let places: Vec<String> = by_place
        .iter_mut()
        .map(|(after, took)| {
            let most = took.iter().copied().fold(0.0, f64::max);
            format!(
                "{after} after: {:.0} ms, {most:.0} at the most",
                median(took)
            )
        })
        .collect();
    gate.check(
        missed == 0 && !clicks.is_empty(),
        &format!(
            "{}: a click on the line shows the very picture of its place, {} of {}",
            film.name,
            clicks.len() - missed,
            clicks.len()
        ),
    );
    // Timed, as the plan asks, and held against no figure: it is the player's own work.
    println!(
        "measured, {} at {}x{}, {:.1} MB, a picture a player can start from every {} pictures, a {} build: a click shows its picture within {worst:.0} ms at the worst ({})",
        film.name,
        film.index.width,
        film.index.height,
        megabytes(&film.file),
        said["reach"].as_u64().unwrap_or(0),
        if cfg!(debug_assertions) { "debug" } else { "release" },
        places.join("; ")
    );
    let drag = &said["drag"];
    gate.check(
        drag["settle"].is_number() && drag["pictures"].as_u64().unwrap_or(0) > 0,
        &format!(
            "{}: a hand dragged along the line for three seconds is shown {} pictures for {} places asked, the longest wait between two {:.0} ms, and the place it lets go of shows its own picture {:.0} ms after",
            film.name,
            drag["pictures"].as_u64().unwrap_or(0),
            drag["asked"].as_u64().unwrap_or(0),
            drag["longest"].as_f64().unwrap_or(f64::NAN),
            drag["settle"].as_f64().unwrap_or(f64::NAN)
        ),
    );
}

fn swap(gate: &Gate, said: &Value) {
    let shown = |when: &str| said[when]["counter"].as_u64();
    let (before, after) = (shown("before"), shown("after"));
    gate.check(
        before == Some(300)
            && after == Some(u64::from(standing(300, 30)))
            && said["moved"].as_bool() == Some(true),
        &format!(
            "a film changed for another behind its number, as a rename changes it, has another address, and there the page shows the new film: at ten seconds picture {before:?} before and {after:?} after, 300 and {} being each film's own",
            standing(300, 30)
        ),
    );
    println!(
        "measured: at the address the film had before, the page {}",
        match (shown("stale"), said["stale"]["failed"].as_str()) {
            (Some(number), _) => format!(
                "went on showing picture {number}, out of the web view's own memory: an answer's tag does not reach it, so the address has to change with the file"
            ),
            (None, Some(why)) => format!("was given nothing: {why}"),
            (None, None) => "showed no number".to_string(),
        }
    );
}

fn memory_now(since: Instant) -> Memory {
    const MB: f64 = 1024.0 * 1024.0;
    let me = std::process::id();
    let host = counters(me).map_or(0.0, |(private, _)| private as f64 / MB);
    let web: Vec<f64> = descendants(me)
        .into_iter()
        .filter_map(counters)
        .map(|(private, _)| private as f64 / MB)
        .collect();
    Memory {
        at: since.elapsed().as_secs_f64(),
        host,
        web: web.iter().sum(),
        processes: web.len(),
        served: gate().served.load(Ordering::SeqCst),
    }
}

/// How many megabytes `what` rises for each gigabyte served, by least squares.
fn follows(samples: &[Memory], what: impl Fn(&Memory) -> f64) -> f64 {
    let count = samples.len() as f64;
    let served = |one: &Memory| one.served as f64 / GIGABYTE as f64;
    let (mean_served, mean_what) = (
        samples.iter().map(served).sum::<f64>() / count,
        samples.iter().map(&what).sum::<f64>() / count,
    );
    let spread: f64 = samples
        .iter()
        .map(|one| (served(one) - mean_served).powi(2))
        .sum();
    if spread == 0.0 {
        return 0.0;
    }
    samples
        .iter()
        .map(|one| (served(one) - mean_served) * (what(one) - mean_what))
        .sum::<f64>()
        / spread
}

fn memory(gate: &'static Gate, said: &Value) {
    if said["begins"].as_bool() == Some(true) {
        gate.moving.store(true, Ordering::SeqCst);
        std::thread::spawn(move || {
            let since = Instant::now();
            let mut minute = 0;
            while gate.moving.load(Ordering::SeqCst) {
                let now = memory_now(since);
                if now.at >= f64::from(minute) * 60.0 {
                    println!(
                        "minute {minute}: this program {:.1} MB, the web view {:.1} MB in {} programs, {:.2} GB served in {} answers",
                        now.host,
                        now.web,
                        now.processes,
                        now.served as f64 / GIGABYTE as f64,
                        gate.answered.load(Ordering::SeqCst)
                    );
                    minute += 1;
                }
                if let Ok(mut all) = gate.memory.lock() {
                    all.push(now);
                }
                std::thread::sleep(Duration::from_secs(5));
            }
        });
        return;
    }
    gate.moving.store(false, Ordering::SeqCst);
    let all = gate
        .memory
        .lock()
        .map(|all| all.clone())
        .unwrap_or_default();
    println!(
        "the page moved to {} places, {} of them with no new picture, and played {} times",
        said["seeks"], said["missed"], said["played"]
    );
    let later: Vec<Memory> = all.iter().copied().filter(|one| one.at >= 120.0).collect();
    let (Some(first), Some(last)) = (later.first(), later.last()) else {
        println!("the moving about ended before its second minute, so its memory is not judged");
        return;
    };
    let served = (last.served - first.served) as f64 / GIGABYTE as f64;
    let (host_follows, web_follows) = (
        follows(&later, |one| one.host),
        follows(&later, |one| one.web),
    );
    // What each grew by is read off the line through every reading, never off two of them:
    // a reading moves by a slice or two in flight, and by whatever the web view holds ready.
    let (host, web) = (host_follows * served, web_follows * served);
    let between = |what: fn(&Memory) -> f64| {
        let all = later.iter().map(what);
        (
            all.clone().fold(f64::INFINITY, f64::min),
            all.fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let ((host_least, host_most), (web_least, web_most)) =
        (between(|one| one.host), between(|one| one.web));
    gate.check(
        last.at - first.at >= 60.0
            && served >= 1.0
            && host <= HOST_GROWS
            && web <= WEB_GROWS
            && host_follows <= FOLLOWS
            && web_follows <= FOLLOWS,
        &format!(
            "from minute 2 to minute {:.1} of moving about, with {served:.2} GB served and {} readings: this program stood between {host_least:.0} and {host_most:.0} MB and grew by {host:.1}, {HOST_GROWS} allowed; the web view stood between {web_least:.0} and {web_most:.0} MB and grew by {web:.1}, {WEB_GROWS} allowed; for each gigabyte served they rose by {host_follows:.2} and {web_follows:.2} MB, {FOLLOWS} allowed, where keeping what was served would be 1024",
            last.at / 60.0,
            later.len()
        ),
    );
}

/// The page is done: what the looks came to, what the address served, and the verdict.
#[tauri::command(async)]
fn play_done(app: AppHandle) {
    let gate = gate();
    gate.hear();
    if gate.asked.policy_before {
        return leave(&app, 0);
    }
    let looks = gate
        .looks
        .lock()
        .map(|mut all| std::mem::take(&mut *all))
        .unwrap_or_default();
    for ((section, id), looks) in &looks {
        let Ok((_, film)) = gate.film(*id) else {
            continue;
        };
        let name = &film.name;
        gate.check(
            looks.agree == looks.count,
            &format!(
                "{name}, {section}: the page's time, the picture the host decodes for it and the number in the picture agree in {} of {} places; the page's time lies {:.2} millionths of a second from the file's own at the most, and the reader decoded {} pictures at the most to reach one{}",
                looks.agree,
                looks.count,
                looks.off * 1e6,
                looks.decoded_most,
                looks.disagreed.as_ref().map_or_else(String::new, |how| format!("; the first that did not: {how}"))
            ),
        );
        gate.check(
            looks.shows_asked == looks.asked,
            &format!(
                "{name}, {section}: a place moved to shows the picture whose time it lies in, {} of {}{}",
                looks.shows_asked,
                looks.asked,
                looks.elsewhere.as_ref().map_or_else(String::new, |how| format!("; the first that did not: {how}"))
            ),
        );
        let has_patches = film
            .truth
            .as_ref()
            .is_some_and(|truth| !truth.patches().is_empty());
        if has_patches {
            gate.check(
                looks.still_from_player <= COLOUR,
                &format!(
                    "{name}, {section}, {} rows: the still's flat colours are the paused player's, the furthest {:.2} of 255 apart and {COLOUR} allowed; from the film's own colours the player is {:.2} and the still {:.2}",
                    film.index.height, looks.still_from_player, looks.player_from_truth, looks.still_from_truth
                ),
            );
        }
        gate.check(
            looks.last_row_player <= COLOUR
                && looks.last_row_still <= COLOUR
                && looks.sizes_right == looks.count,
            &format!(
                "{name}, {section}: the last of its {} rows is the picture's own, corner, ground and corner: the player within {:.2} of their colours and the still within {:.2}; the player says {}x{} in {} of {}",
                film.index.height,
                looks.last_row_player,
                looks.last_row_still,
                film.index.width,
                film.index.height,
                looks.sizes_right,
                looks.count
            ),
        );
        if looks.crops > 0 {
            println!(
                "measured, {name}: where four flat colours meet, a still weighed between the blocks of colour lies {:.2} of 255 from the paused player on average, and one that takes each block's own {:.2}",
                looks.weighed / f64::from(looks.crops),
                looks.blocks / f64::from(looks.crops)
            );
        }
    }
    let (answered, unranged) = (
        gate.answered.load(Ordering::SeqCst),
        gate.unranged.load(Ordering::SeqCst),
    );
    if let Ok(first) = gate.first.lock() {
        for line in first.iter() {
            println!("  {line}");
        }
    }
    gate.check(
        answered > 0 && unranged == 0 && gate.largest.load(Ordering::SeqCst) <= serve::MOST,
        &format!(
            "every request the player made named a range, {answered} of them and {unranged} without one; {:.2} GB went out, never more than {} MB in one answer",
            gate.served.load(Ordering::SeqCst) as f64 / GIGABYTE as f64,
            serve::MOST >> 20
        ),
    );
    let code = gate.tally.lock().map_or(1, |tally| tally.code());
    println!(
        "{}",
        if code == 0 {
            "S5.5: every check passes"
        } else {
            "S5.5: FAILED"
        }
    );
    leave(&app, code);
}
