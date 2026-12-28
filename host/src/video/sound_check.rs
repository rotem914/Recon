//! S5.6's gate, `--video-sound`: both sounds opened and measured, and nothing written.
//!
//! What it settles for the engine (the plan's 3.5): which forms the devices here run at and
//! whether they take the one fixed form; what the computer's sound sends while nothing plays;
//! how long after its moment a packet arrives, which sets how far behind the clock the mixer
//! runs; how far each sound card's clock runs from Windows' own; whether opening the
//! microphone turns the computer's sound down; and whether what is recorded of it follows
//! Windows' volume and mute.
//!
//! `--only devices,silence,tone,drift` runs some of its sections, `--seconds 10` shortens
//! each of the four silences and `--minutes 2` the ten minutes of drift. `--output Realtek`
//! plays on and listens to another output than the default one, for a run that must not touch
//! what a person is listening to, and `--wait-quiet 600` waits so many seconds for the output
//! to fall quiet before it begins. `--broken duck` turns the tone down to a fifth while the
//! microphone is open, as Windows turns other sounds down for a call, and the tone's check
//! must turn red; `--broken call` opens the microphone as a call does and says what follows.
//!
//! The tone is quiet, a hundredth of full, and the volume is never set higher than it was
//! found: the plan's 100% is taken at the volume the person has, then a fifth of it and mute,
//! and all of it is put back whatever happens.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::{
    IAudioClient, IAudioRenderClient, AUDCLNT_E_UNSUPPORTED_FORMAT, AUDCLNT_SHAREMODE_SHARED,
};
use windows::Win32::System::Com::CoTaskMemFree;

use super::frames::now;
use super::judge::Tally;
use super::sound::{As, Com, Device, Form, Shape, Source, Stream};

const SECTIONS: [&str; 4] = ["devices", "silence", "tone", "drift"];

/// The tone: a thousand turns a second, a hundredth of full, which is 40 dB under it.
const TONE: f64 = 1_000.0;
const QUIET: f32 = 0.01;

/// How far the tone may fall when the microphone opens, in dB: the plan's figure.
const FALLS: f64 = 1.0;

/// The loudest the output's meter may show for "nothing is playing" to be believed.
const NOTHING: f32 = 0.0005;

/// The output the gate plays on and listens to, by a part of its name, where that is not to
/// be the one Windows uses by default: `--output Realtek`, for a run that must not touch what
/// a person is listening to.
static OUTPUT: OnceLock<Option<String>> = OnceLock::new();

/// The device a source is: the default one, or for the computer's sound the output named.
fn device<'c>(com: &'c Com, source: Source) -> Result<Device<'c>, String> {
    match (source, OUTPUT.get().and_then(Option::as_ref)) {
        (Source::Computer, Some(named)) => Device::all(com, source)
            .map_err(|err| err.to_string())?
            .into_iter()
            .find(|device| device.name.contains(named.as_str()))
            .ok_or_else(|| format!("no output that is switched on is called {named}")),
        _ => Device::usual(com, source).map_err(|err| err.to_string()),
    }
}

/// What `--video-sound` was asked for.
pub struct Asked {
    only: Option<String>,
    output: Option<String>,
    seconds: f64,
    minutes: f64,
    /// How long to wait for the output to fall quiet before anything is run, in seconds.
    wait_quiet: f64,
    broken: Option<String>,
}

impl Asked {
    pub fn from(value: impl Fn(&str) -> Option<String>) -> Asked {
        let number = |flag: &str, usual: f64| {
            value(flag)
                .and_then(|text| text.parse().ok())
                .unwrap_or(usual)
        };
        Asked {
            only: value("--only"),
            output: value("--output"),
            seconds: number("--seconds", 30.0),
            minutes: number("--minutes", 10.0),
            wait_quiet: number("--wait-quiet", 0.0),
            broken: value("--broken"),
        }
    }
}

/// `--video-sound`.
pub fn run(asked: Asked) -> i32 {
    let mut tally = Tally::default();
    let com = match Com::start() {
        Ok(com) => com,
        Err(err) => {
            tally.check(false, &err);
            return tally.code();
        }
    };
    if let Some(broken) = &asked.broken {
        println!("a fault is put in on purpose: {broken}");
    }
    let _ = OUTPUT.set(asked.output.clone());
    match device(&com, Source::Computer) {
        Ok(output) => println!(
            "the computer's sound is {}{}",
            output.name,
            if asked.output.is_some() {
                ", named for this run in place of the output Windows uses by default"
            } else {
                ", the output Windows uses by default"
            }
        ),
        Err(why) => println!("the computer's sound: {why}"),
    }
    if asked.wait_quiet > 0.0 {
        match quiet_within(&com, asked.wait_quiet) {
            Ok(true) => println!("the output is quiet and not muted: the run begins"),
            Ok(false) => {
                println!(
                    "NOT RUN: in {:.0} s the output was never quiet for five seconds in a row with its mute off",
                    asked.wait_quiet
                );
                return 2;
            }
            Err(why) => {
                tally.check(false, &format!("waiting for quiet: {why}"));
                return tally.code();
            }
        }
    }
    for section in SECTIONS.into_iter().filter(|section| {
        asked
            .only
            .as_ref()
            .is_none_or(|only| only.split(',').any(|one| one == *section))
    }) {
        println!("=== {section}");
        let done = match section {
            "devices" => devices(&com, &mut tally),
            "silence" => silence(&com, &asked),
            "tone" => tone(&com, &asked, &mut tally),
            _ => drift(&asked, &mut tally),
        };
        if let Err(err) = done {
            tally.check(false, &format!("{section}: {err}"));
        }
    }
    println!(
        "{}",
        if tally.code() == 0 {
            "S5.6: every check passes"
        } else {
            "S5.6: FAILED"
        }
    );
    tally.code()
}

// ---------- something playing ----------

/// Something playing on the default output until it is let go: a steady tone, or silence,
/// which keeps the output running all the same.
struct Player {
    stop: Arc<AtomicBool>,
    /// How much of its loudness the tone is played at, as the bits of a number from 0 to 1.
    share: Arc<AtomicU32>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Player {
    /// `level` is how loud the tone is, 1 being full; with none, it plays silence.
    fn start(level: Option<f32>) -> Result<Player, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let share = Arc::new(AtomicU32::new(1f32.to_bits()));
        let (started, wait) = mpsc::channel();
        let (told, shared) = (stop.clone(), share.clone());
        let thread = std::thread::spawn(move || {
            let playing = Self::play(level, &told, &shared, &started);
            if let Err(err) = playing {
                let _ = started.send(Err(err));
            }
        });
        match wait.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(Player {
                stop,
                share,
                thread: Some(thread),
            }),
            Ok(Err(err)) => Err(err),
            Err(_) => Err("the output did not start playing in five seconds".to_string()),
        }
    }

    /// Plays the tone at so much of its loudness from now on: what Windows does to other
    /// sounds for a call, done to the tone on purpose.
    fn turn_to(&self, share: f32) {
        self.share.store(share.to_bits(), Ordering::SeqCst);
    }

    fn play(
        level: Option<f32>,
        stop: &AtomicBool,
        share: &AtomicU32,
        started: &mpsc::Sender<Result<(), String>>,
    ) -> Result<(), String> {
        let step = |what: &'static str| move |err: windows::core::Error| format!("{what}: {err}");
        let com = Com::start()?;
        let device = device(&com, Source::Computer)?;
        let client: IAudioClient = device.activate().map_err(|err| err.to_string())?;
        unsafe {
            let own = client.GetMixFormat().map_err(step("the output's form"))?;
            let form = Form::of(own);
            let opened = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, own, None);
            CoTaskMemFree(Some(own as *const _));
            opened.map_err(step("the output opened"))?;
            if level.is_some() && !matches!((form.float, form.bits), (true, 32) | (false, 16)) {
                return Err(format!(
                    "the output runs at {form}, which the tone is not made in"
                ));
            }
            let render: IAudioRenderClient = client.GetService().map_err(step("the way in"))?;
            let room = client.GetBufferSize().map_err(step("the output's room"))?;
            client.Start().map_err(step("the output started"))?;
            let _ = started.send(Ok(()));
            let (frame, rate) = (form.frame(), f64::from(form.rate));
            let mut moment = 0u64;
            while !stop.load(Ordering::SeqCst) {
                let free = room - client.GetCurrentPadding().map_err(step("the room left"))?;
                if free > 0 {
                    let into = render.GetBuffer(free).map_err(step("room to play into"))?;
                    let bytes = std::slice::from_raw_parts_mut(into, free as usize * frame);
                    bytes.fill(0);
                    if let Some(level) = level {
                        for one in bytes.chunks_exact_mut(frame) {
                            let turn = moment as f64 * TONE / rate * std::f64::consts::TAU;
                            let sample = turn.sin() as f32
                                * level
                                * f32::from_bits(share.load(Ordering::Relaxed));
                            for channel in one.chunks_exact_mut(usize::from(form.bits / 8)) {
                                if form.float {
                                    channel.copy_from_slice(&sample.to_le_bytes());
                                } else {
                                    let short = (sample * f32::from(i16::MAX)) as i16;
                                    channel.copy_from_slice(&short.to_le_bytes());
                                }
                            }
                            moment += 1;
                        }
                    }
                    render
                        .ReleaseBuffer(free, 0)
                        .map_err(step("what was played"))?;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = client.Stop();
        }
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Windows' volume for the output, put back as it was found when this is let go, whatever
/// happened meanwhile; and left alone altogether when it was only read.
struct Volume {
    of: IAudioEndpointVolume,
    was: f32,
    was_muted: bool,
    touched: std::cell::Cell<bool>,
}

impl Volume {
    fn of(device: &Device<'_>) -> Result<Volume, String> {
        let of: IAudioEndpointVolume = device.activate().map_err(|err| err.to_string())?;
        unsafe {
            Ok(Volume {
                was: of
                    .GetMasterVolumeLevelScalar()
                    .map_err(|err| format!("the volume read: {err}"))?,
                was_muted: of
                    .GetMute()
                    .map_err(|err| format!("the mute read: {err}"))?
                    .as_bool(),
                touched: std::cell::Cell::new(false),
                of,
            })
        }
    }

    /// Never louder than it was found.
    fn set(&self, level: f32, muted: bool) -> Result<(), String> {
        self.touched.set(true);
        unsafe {
            self.of
                .SetMasterVolumeLevelScalar(level.min(self.was), std::ptr::null())
                .and_then(|()| self.of.SetMute(muted, std::ptr::null()))
                .map_err(|err| format!("the volume set: {err}"))
        }
    }
}

impl Drop for Volume {
    fn drop(&mut self) {
        if !self.touched.get() {
            return;
        }
        unsafe {
            let _ = self
                .of
                .SetMasterVolumeLevelScalar(self.was, std::ptr::null());
            let _ = self.of.SetMute(self.was_muted, std::ptr::null());
        }
    }
}

/// Waits, so many seconds at the most, until the output has been quiet for five seconds in a
/// row with its mute off: the moment a run that needs silence may begin. `--wait-quiet 600`.
fn quiet_within(com: &Com, seconds: f64) -> Result<bool, String> {
    let output = device(com, Source::Computer)?;
    let until = Instant::now() + Duration::from_secs_f64(seconds);
    while Instant::now() < until {
        if Volume::of(&output)?.was_muted {
            std::thread::sleep(Duration::from_secs(5));
        } else if loudest(&output, Duration::from_secs(5))? <= NOTHING {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The loudest the output's own meter shows over so long: nothing, when nothing plays.
fn loudest(device: &Device<'_>, over: Duration) -> Result<f32, String> {
    let meter: IAudioMeterInformation = device.activate().map_err(|err| err.to_string())?;
    let until = Instant::now() + over;
    let mut loudest = 0f32;
    while Instant::now() < until {
        loudest = loudest
            .max(unsafe { meter.GetPeakValue() }.map_err(|err| format!("the meter: {err}"))?);
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(loudest)
}

// ---------- listening ----------

/// What a source is listened to as.
#[derive(Clone, Copy)]
struct Listen {
    source: Source,
    shape: Shape,
    how: As,
    /// Whether what it gives is kept, to be weighed afterwards.
    keep: bool,
}

/// What one source gave while it was listened to.
#[derive(Default)]
struct Heard {
    form: Option<Form>,
    listened: f64,
    packets: u64,
    frames: u64,
    silent: u64,
    after_gaps: u64,
    wrong_stamps: u64,
    /// How long after its first sample each packet reached this program, in milliseconds.
    late: Vec<f32>,
    /// The longest this program waited between two packets, in milliseconds.
    longest_wait: f64,
    /// How many waits ended on sound, and how many of those on more than one packet.
    waits: u64,
    several: u64,
    /// For every packet: the seconds since the first one by its stamp, and by how many
    /// milliseconds the stamps have run ahead of the samples counted.
    ahead: Vec<(f64, f64)>,
    /// The same by this program's own reading of the clock, and nothing of Windows' stamps
    /// in it: for the first packet of every wait, the seconds since the first packet arrived,
    /// and by how many milliseconds that has run ahead of the samples counted.
    arrived_ahead: Vec<(f64, f64)>,
    /// Once a second, what Windows calls the stream's own count: the moment on Windows' clock
    /// and the sound it says has passed, both in seconds.
    card: Vec<(f64, f64)>,
    /// The first channel, when kept, and for each packet its stamp and where its samples begin.
    samples: Vec<f32>,
    begins: Vec<(i64, usize)>,
}

/// Listens to one source on this thread until `stop` is set, and says through `opened` the
/// moment it began, or why it could not.
fn hear(
    wanted: Listen,
    opened: Option<mpsc::Sender<Result<i64, String>>>,
    stop: &AtomicBool,
) -> Result<Heard, String> {
    let listen = || -> Result<Heard, String> {
        let com = Com::start()?;
        // Opened as a call, it is the device Windows keeps for calls that is opened.
        let device = match wanted.how {
            As::Call => Device::for_calls(&com, wanted.source).map_err(|err| err.to_string())?,
            As::AnyProgram => device(&com, wanted.source)?,
        };
        let stream = Stream::open(&device, wanted.source, wanted.shape, wanted.how)
            .map_err(|err| err.to_string())?;
        stream.start().map_err(|err| err.to_string())?;
        if let Some(opened) = &opened {
            let _ = opened.send(Ok(now()));
        }
        let mut heard = Heard {
            form: Some(stream.form),
            ..Heard::default()
        };
        let rate = f64::from(stream.form.rate);
        let since = Instant::now();
        let (mut first, mut before, mut card_at) = (None, now(), 0.0);
        let mut began = None;
        while !stop.load(Ordering::SeqCst) {
            let mut arrived = None;
            let came = stream
                .read(50, |packet| {
                    // The moment the wait ended, the same for every packet it ended on.
                    let ended_the_wait = arrived.is_none();
                    let arrived = *arrived.get_or_insert_with(now);
                    let first = *first.get_or_insert(packet.stamp);
                    heard.packets += 1;
                    heard.silent += u64::from(packet.silent);
                    heard.after_gaps += u64::from(packet.after_a_gap);
                    heard.wrong_stamps += u64::from(packet.stamp_wrong);
                    heard
                        .late
                        .push(((arrived - packet.stamp) as f64 / 1e4) as f32);
                    heard.longest_wait = heard.longest_wait.max((arrived - before) as f64 / 1e4);
                    before = arrived;
                    let by_stamp = (packet.stamp - first) as f64 / 1e7;
                    let by_count = heard.frames as f64 / rate;
                    heard.ahead.push((by_stamp, (by_stamp - by_count) * 1000.0));
                    if ended_the_wait {
                        heard.waits += 1;
                        let by_arrival = (arrived - *began.get_or_insert(arrived)) as f64 / 1e7;
                        heard
                            .arrived_ahead
                            .push((by_arrival, (by_arrival - by_count) * 1000.0));
                    }
                    if wanted.keep {
                        heard.begins.push((packet.stamp, heard.samples.len()));
                        if packet.silent {
                            let nothing = heard.samples.len() + packet.frames as usize;
                            heard.samples.resize(nothing, 0.0);
                        } else {
                            stream.form.first_channel(packet.bytes, &mut heard.samples);
                        }
                    }
                    heard.frames += u64::from(packet.frames);
                })
                .map_err(|err| err.to_string())?;
            heard.several += u64::from(came > 1);
            if since.elapsed().as_secs_f64() >= card_at {
                card_at += 1.0;
                // A card that has counted nothing yet names no moment, and is not a reading.
                if let Some((sound, moment)) = stream.card_says().filter(|said| said.1 > 0) {
                    heard.card.push((moment as f64 / 1e7, sound));
                }
            }
        }
        heard.listened = since.elapsed().as_secs_f64();
        Ok(heard)
    };
    let heard = listen();
    if let (Err(err), Some(opened)) = (&heard, &opened) {
        let _ = opened.send(Err(err.clone()));
    }
    heard
}

/// How many of `y` there are for each one of `x`, by least squares.
fn slope(points: &[(f64, f64)]) -> f64 {
    let count = points.len() as f64;
    let (mean_x, mean_y) = (
        points.iter().map(|point| point.0).sum::<f64>() / count,
        points.iter().map(|point| point.1).sum::<f64>() / count,
    );
    let spread: f64 = points.iter().map(|point| (point.0 - mean_x).powi(2)).sum();
    if points.len() < 2 || spread == 0.0 {
        return 0.0;
    }
    points
        .iter()
        .map(|point| (point.0 - mean_x) * (point.1 - mean_y))
        .sum::<f64>()
        / spread
}

/// How strong one tone is in a stretch of samples, 1 being full.
fn strength(samples: &[f32], rate: f64, tone: f64) -> f64 {
    let (mut with, mut across) = (0.0f64, 0.0f64);
    for (n, &sample) in samples.iter().enumerate() {
        let turn = n as f64 * tone / rate * std::f64::consts::TAU;
        with += f64::from(sample) * turn.cos();
        across += f64::from(sample) * turn.sin();
    }
    2.0 * with.hypot(across) / samples.len().max(1) as f64
}

impl Heard {
    /// How loud the tone is in what was heard between two moments, in dB under full, or none
    /// when less than a tenth of a second was heard there.
    fn tone(&self, from: i64, to: i64) -> Option<f64> {
        let rate = f64::from(self.form?.rate);
        let begins = |moment: i64| {
            self.begins
                .iter()
                .find(|(stamp, _)| *stamp >= moment)
                .map(|&(_, at)| at)
        };
        let (start, end) = (begins(from)?, begins(to).unwrap_or(self.samples.len()));
        (end > start + (rate / 10.0) as usize).then(|| {
            20.0 * strength(&self.samples[start..end], rate, TONE)
                .max(1e-9)
                .log10()
        })
    }

    /// How late its packets were, in milliseconds: in the middle, for 999 in a thousand, and
    /// at the worst.
    fn lateness(&self) -> (f32, f32, f32) {
        let mut late = self.late.clone();
        late.sort_by(f32::total_cmp);
        let at = |part: f64| {
            late.get(((late.len() as f64 * part) as usize).min(late.len().saturating_sub(1)))
                .copied()
                .unwrap_or(f32::NAN)
        };
        (at(0.5), at(0.999), at(1.0))
    }

    /// By how many parts in a million its sound card counts slower than Windows' clock, three
    /// ways: by the stamps Windows puts on its packets; by the moments the packets reached
    /// this program, which has nothing of Windows' stamps in it; and by what Windows calls the
    /// stream's own count, where it gives one.
    fn slow(&self) -> (f64, Option<f64>, Option<f64>) {
        let by_arrival =
            (self.arrived_ahead.len() > 2).then(|| slope(&self.arrived_ahead) * 1000.0);
        let by_count = (self.card.len() > 2).then(|| (1.0 - slope(&self.card)) * 1e6);
        (slope(&self.ahead) * 1000.0, by_arrival, by_count)
    }

    fn a_second(&self) -> f64 {
        self.packets as f64 / self.listened.max(1e-9)
    }

    /// How far a packet's stamp lay from its arrival, in the middle of its first minute and
    /// of its last, in milliseconds: after it when the stamp is of a moment gone by, before
    /// it, and so below nothing, when the stamp is of a moment to come.
    fn early_and_late(&self) -> (f32, f32) {
        let minute = (self.a_second() * 60.0) as usize;
        let middle = |some: &[f32]| {
            let mut some = some.to_vec();
            some.sort_by(f32::total_cmp);
            some.get(some.len() / 2).copied().unwrap_or(f32::NAN)
        };
        let first = minute.clamp(1, self.late.len().max(1)).min(self.late.len());
        (
            middle(&self.late[..first]),
            middle(&self.late[self.late.len() - first..]),
        )
    }
}

fn dbs(level: Option<f64>) -> String {
    match level {
        Some(level) if level > -150.0 => format!("{level:.1} dB"),
        Some(_) => "nothing at all".to_string(),
        None => "no sound to weigh".to_string(),
    }
}

// ---------- the sections ----------

/// What Windows takes a device for, by its own number.
fn kind(number: u32) -> &'static str {
    match number {
        0 => "a device across the network",
        1 => "speakers",
        2 => "a line",
        3 => "headphones",
        4 => "a microphone",
        5 => "a headset",
        6 => "a handset",
        8 => "a digital output",
        9 => "a display's own sound",
        _ => "of no kind it says",
    }
}

/// Every device's form, whether it takes the fixed one, and the refusal forced once.
fn devices(com: &Com, tally: &mut Tally) -> Result<(), String> {
    let (mut eight, mut bluetooth) = (false, false);
    for source in [Source::Microphone, Source::Computer] {
        let usual = Device::usual(com, source).map(|device| device.name);
        let all = Device::all(com, source).map_err(|err| err.to_string())?;
        println!(
            "{}: {} switched on, by default {}",
            if source == Source::Microphone {
                "taking sound in"
            } else {
                "giving sound out"
            },
            all.len(),
            match &usual {
                Ok(name) => name.clone(),
                Err(why) => format!("none ({why})"),
            }
        );
        for device in &all {
            let taken = |shape| match Stream::open(device, source, shape, As::AnyProgram) {
                Ok(stream) => format!("taken, as {}", stream.form),
                Err(why) => format!("REFUSED, {why}"),
            };
            match device.runs_at() {
                Ok((form, turn)) => {
                    eight |= source == Source::Computer && form.channels >= 8;
                    println!(
                        "  {}: {} on {}; it runs at {form}, a turn of {:.1} ms; the fixed form is {}; its own is {}",
                        device.name,
                        kind(device.kind),
                        device.bus,
                        turn as f64 / 1e4,
                        taken(Shape::Fixed),
                        taken(Shape::Own)
                    );
                }
                Err(why) => println!("  {}: its form is not to be read, {why}", device.name),
            }
            bluetooth |= device.bus.starts_with("BTH");
        }
        let Ok(device) = device(com, source) else {
            println!("{source} is not judged here: there is none");
            continue;
        };
        let fixed = Stream::open(&device, source, Shape::Fixed, As::AnyProgram);
        tally.check(
            fixed
                .as_ref()
                .is_ok_and(|stream| stream.form == Form::FIXED),
            &format!(
                "{source} takes the one fixed form, {}, with Windows converting: {}",
                Form::FIXED,
                match &fixed {
                    Ok(_) => device.name.clone(),
                    Err(why) => why.to_string(),
                }
            ),
        );
        drop(fixed);
        // The refusal, forced: a rate the device does not run at, and no converting asked for.
        let (own, _) = device.runs_at().map_err(|err| err.to_string())?;
        let odd = Form {
            rate: own.rate + 1,
            ..Form::FIXED
        };
        let refused = Stream::open_as(&device, source, Some(odd), false, As::AnyProgram)
            .err()
            .map(|why| why.code);
        // The computer's sound gives nothing while nothing plays, so silence is played for it.
        let _playing = Player::start(None)?;
        let stop = AtomicBool::new(false);
        let heard = std::thread::scope(|scope| {
            let listening = scope.spawn(|| {
                hear(
                    Listen {
                        source,
                        shape: Shape::Own,
                        how: As::AnyProgram,
                        keep: false,
                    },
                    None,
                    &stop,
                )
            });
            std::thread::sleep(Duration::from_secs(1));
            stop.store(true, Ordering::SeqCst);
            listening
                .join()
                .unwrap_or(Err("the listening ended badly".to_string()))
        });
        tally.check(
            refused == Some(AUDCLNT_E_UNSUPPORTED_FORMAT)
                && heard.as_ref().is_ok_and(|heard| heard.packets > 0),
            &format!(
                "asked for {odd} with no converting, Windows refuses {source} with {}, and it opens in its own form and gives {}",
                refused.map_or_else(|| "nothing".to_string(), |code| format!("0x{:08X}", code.0 as u32)),
                match &heard {
                    Ok(heard) => format!("{} packets in a second", heard.packets),
                    Err(why) => why.clone(),
                }
            ),
        );
    }
    println!(
        "an output of eight channels: {}; a Bluetooth device: {}",
        if eight {
            "there is one here, listed above"
        } else {
            "none here, so what a 7.1 output does to the level stays unverified"
        },
        if bluetooth {
            "there is one here, listed above"
        } else {
            "none here, so a Bluetooth headset stays unverified"
        }
    );
    Ok(())
}

/// What listening to one source came to, or why it could not be listened to.
type Listened = Result<Heard, String>;

/// Both sources listened to for so long, and the loudest the output's meter showed meanwhile.
fn both(com: &Com, shape: Shape, over: Duration) -> Result<(Listened, Listened, f32), String> {
    let output = device(com, Source::Computer)?;
    let stop = AtomicBool::new(false);
    let listen = |source| Listen {
        source,
        shape,
        how: As::AnyProgram,
        keep: false,
    };
    std::thread::scope(|scope| {
        let ended = || Err("the listening ended badly".to_string());
        let microphone = scope.spawn(|| hear(listen(Source::Microphone), None, &stop));
        let computer = scope.spawn(|| hear(listen(Source::Computer), None, &stop));
        let shown = loudest(&output, over);
        stop.store(true, Ordering::SeqCst);
        let heard = (
            microphone.join().unwrap_or_else(|_| ended()),
            computer.join().unwrap_or_else(|_| ended()),
        );
        Ok((heard.0, heard.1, shown?))
    })
}

fn packets(what: &str, heard: &Result<Heard, String>) -> String {
    match heard {
        Err(why) => format!("{what} did not open: {why}"),
        Ok(heard) if heard.packets == 0 => format!("{what} gave no packet at all"),
        Ok(heard) => format!(
            "{what} gave {} packets, {:.1} a second, {} of them said to hold nothing, {:.1} ms of sound each, the longest wait between two {:.0} ms",
            heard.packets,
            heard.a_second(),
            heard.silent,
            heard.frames as f64 / heard.packets as f64 / f64::from(heard.form.map_or(1, |form| form.rate)) * 1000.0,
            heard.longest_wait
        ),
    }
}

/// What both sources send while nothing plays, and while silence is kept playing, each in the
/// fixed form and in the device's own.
fn silence(com: &Com, asked: &Asked) -> Result<(), String> {
    for (keeps_playing, shape) in [
        (false, Shape::Fixed),
        (false, Shape::Own),
        (true, Shape::Fixed),
        (true, Shape::Own),
    ] {
        let _playing = keeps_playing.then(|| Player::start(None)).transpose()?;
        let (microphone, computer, shown) =
            both(com, shape, Duration::from_secs_f64(asked.seconds))?;
        println!(
            "measured, {} and {}, {:.0} s: {}; {}; the output's meter showed {shown:.4} at the most{}",
            if keeps_playing {
                "silence kept playing"
            } else {
                "nothing playing"
            },
            if shape == Shape::Fixed {
                "the fixed form"
            } else {
                "each device's own form"
            },
            asked.seconds,
            packets("the computer's sound", &computer),
            packets("the microphone", &microphone),
            if shown > NOTHING {
                ", so something else was playing and this says nothing of silence"
            } else {
                ""
            }
        );
    }
    Ok(())
}

/// A steady tone as the computer's sound has it: before and after the microphone opens, and
/// at Windows' volume as it is, at a fifth of it, and muted.
fn tone(com: &Com, asked: &Asked, tally: &mut Tally) -> Result<(), String> {
    let output = device(com, Source::Computer)?;
    let before = loudest(&output, Duration::from_secs(1))?;
    if before > NOTHING {
        println!(
            "NOT RUN: something is playing on the output, its meter at {before:.4}; the tone is weighed only on a computer that is quiet, and the volume is not touched"
        );
        return Ok(());
    }
    let how = if asked.broken.as_deref() == Some("call") {
        As::Call
    } else {
        As::AnyProgram
    };
    let volume = Volume::of(&output)?;
    if volume.was_muted {
        println!(
            "NOT RUN: the output is muted; the gate does not unmute what a person muted, and a muted output may record as nothing"
        );
        return Ok(());
    }
    let playing = Player::start(Some(QUIET))?;
    let ducked = asked.broken.as_deref() == Some("duck");
    let (stop, stop_microphone) = (AtomicBool::new(false), AtomicBool::new(false));
    // Every wait is spent on the output's meter: whatever else plays meanwhile is in what is
    // weighed, and makes it worth nothing.
    let shown = std::cell::Cell::new(0f32);
    let rest = |seconds: f64| {
        let now = loudest(&output, Duration::from_secs_f64(seconds)).unwrap_or(f32::MAX);
        shown.set(shown.get().max(now));
    };
    // A stretch of two seconds, begun after what came before has settled.
    let stretch = |settle: f64| {
        rest(settle);
        let from = now();
        rest(2.0);
        (from, now())
    };
    let (heard, opened, marks) = std::thread::scope(|scope| {
        let computer = scope.spawn(|| {
            hear(
                Listen {
                    source: Source::Computer,
                    shape: Shape::Fixed,
                    how: As::AnyProgram,
                    keep: true,
                },
                None,
                &stop,
            )
        });
        let alone = stretch(2.0);
        let (said, wait) = mpsc::channel();
        let until = &stop_microphone;
        let microphone = scope.spawn(move || {
            hear(
                Listen {
                    source: Source::Microphone,
                    shape: Shape::Fixed,
                    how,
                    keep: false,
                },
                Some(said),
                until,
            )
        });
        let opened = wait
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|_| Err("it did not open in five seconds".to_string()));
        if ducked {
            playing.turn_to(0.2);
        }
        let with_microphone = stretch(1.0);
        stop_microphone.store(true, Ordering::SeqCst);
        let _ = microphone.join();
        playing.turn_to(1.0);
        let after = stretch(1.5);
        // The volume: a fifth of what it was found at, then muted, then as it was. Left alone
        // once something else has begun to play: it is a person's own sound that would be
        // turned down.
        let (fifth, muted, restored) = if shown.get() > 3.0 * QUIET {
            let left = || Err("left alone, something else was playing".to_string());
            (left(), left(), Ok(()))
        } else {
            (
                volume.set(volume.was / 5.0, false).map(|()| stretch(0.5)),
                volume.set(volume.was, true).map(|()| stretch(0.5)),
                volume.set(volume.was, volume.was_muted),
            )
        };
        rest(0.3);
        stop.store(true, Ordering::SeqCst);
        (
            computer
                .join()
                .unwrap_or(Err("the listening ended badly".to_string())),
            opened,
            (alone, with_microphone, after, fifth, muted, restored),
        )
    });
    let (alone, with_microphone, after, fifth, muted, restored) = marks;
    drop(volume);
    if shown.get() > 3.0 * QUIET {
        println!(
            "NOT RUN: something else played while the tone was weighed, the output's meter at {:.4} where the tone alone shows {QUIET}; nothing is judged from it, and the volume is as it was",
            shown.get()
        );
        return Ok(());
    }
    let heard = heard?;
    println!(
        "while the tone played: {}; the output's meter showed {:.4} at the most, the tone itself being {QUIET}",
        packets("the computer's sound", &Ok(Heard {
            form: heard.form,
            listened: heard.listened,
            packets: heard.packets,
            frames: heard.frames,
            silent: heard.silent,
            longest_wait: heard.longest_wait,
            ..Heard::default()
        })),
        shown.get()
    );
    let level = |(from, to): (i64, i64)| heard.tone(from, to);
    let (was, with, back) = (level(alone), level(with_microphone), level(after));
    let fell = match (was, with) {
        (Some(was), Some(with)) => Some(was - with),
        _ => None,
    };
    // A fall is the tone lower while the microphone is open than both before it and after.
    // A tone that is not as loud after as before was not steady by itself, an output waking
    // from a long rest brings its sound up over some seconds, and then nothing is shown.
    let dipped = match (was, with, back) {
        (Some(was), Some(with), Some(back)) => with < was.min(back) - FALLS,
        _ => false,
    };
    let steady = matches!((was, back), (Some(was), Some(back)) if (was - back).abs() <= FALLS);
    if opened.is_ok() && !dipped && !steady && was.is_some() && back.is_some() {
        println!(
            "NOT RUN: the tone was not steady by itself, recorded at {} before the microphone opened, {} with it open and {} after: nothing is judged from it",
            dbs(was),
            dbs(with),
            dbs(back)
        );
        return Ok(());
    }
    tally.check(
        // A tone that was not recorded at all shows nothing, however alike the stretches are.
        opened.is_ok()
            && was.is_some_and(|was| was > -110.0)
            && !dipped
            && fell.is_some_and(|fell| fell.abs() <= FALLS),
        &format!(
            "opening the microphone {} leaves the computer's sound as loud as it was: a tone played at {:.0} dB is recorded at {} before, {} with the microphone open and {} after it is closed, {} and {FALLS} dB allowed{}",
            if how == As::Call { "as a call" } else { "as any program does" },
            20.0 * f64::from(QUIET).log10(),
            dbs(was),
            dbs(with),
            dbs(back),
            fell.map_or_else(|| "nothing to compare".to_string(), |fell| format!("a fall of {fell:.2} dB")),
            match &opened {
                Ok(_) => String::new(),
                Err(why) => format!("; the microphone: {why}"),
            }
        ),
    );
    let (percent, turned_down) = volume_now(&output).unwrap_or((f32::NAN, f32::NAN));
    println!(
        "measured, Windows' volume against what is recorded of the computer's sound: at the volume found, {percent:.0}%, which Windows itself calls {turned_down:.1} dB, the tone played at {:.0} dB is recorded at {}; at a fifth of it, {}; muted, {}; put back: {}",
        20.0 * f64::from(QUIET).log10(),
        dbs(back),
        match fifth {
            Ok(marks) => dbs(level(marks)),
            Err(why) => why,
        },
        match muted {
            Ok(marks) => dbs(level(marks)),
            Err(why) => why,
        },
        match restored {
            Ok(()) => "as it was".to_string(),
            Err(why) => why,
        }
    );
    Ok(())
}

/// Windows' volume for a device now: of a hundred, and as Windows itself says how far that
/// turns the sound down, in dB.
fn volume_now(device: &Device<'_>) -> Result<(f32, f32), String> {
    let of: IAudioEndpointVolume = device.activate().map_err(|err| err.to_string())?;
    unsafe {
        of.GetMasterVolumeLevelScalar()
            .and_then(|level| Ok((level * 100.0, of.GetMasterVolumeLevel()?)))
    }
    .map_err(|err| err.to_string())
}

/// Ten minutes of both sources: how late their packets are, and how far each sound card's
/// clock runs from Windows' own.
fn drift(asked: &Asked, tally: &mut Tally) -> Result<(), String> {
    // Silence kept playing, so that the computer's sound has packets to send.
    let _playing = Player::start(None)?;
    let stop = AtomicBool::new(false);
    let listen = |source| Listen {
        source,
        shape: Shape::Fixed,
        how: As::AnyProgram,
        keep: false,
    };
    let heard = std::thread::scope(|scope| {
        let ended = || Err("the listening ended badly".to_string());
        let microphone = scope.spawn(|| hear(listen(Source::Microphone), None, &stop));
        let computer = scope.spawn(|| hear(listen(Source::Computer), None, &stop));
        std::thread::sleep(Duration::from_secs_f64(asked.minutes * 60.0));
        stop.store(true, Ordering::SeqCst);
        [
            (
                Source::Microphone,
                microphone.join().unwrap_or_else(|_| ended()),
            ),
            (
                Source::Computer,
                computer.join().unwrap_or_else(|_| ended()),
            ),
        ]
    });
    let mut behind = 0f32;
    for (source, heard) in heard {
        let heard = match heard {
            Ok(heard) if heard.packets > 0 => heard,
            Ok(_) => {
                tally.check(
                    false,
                    &format!("{source} gave no packet in {} minutes", asked.minutes),
                );
                continue;
            }
            Err(why) => {
                tally.check(false, &format!("{source} was not listened to: {why}"));
                continue;
            }
        };
        let rate = f64::from(heard.form.map_or(1, |form| form.rate));
        let each = heard.frames as f64 / heard.packets as f64 / rate * 1000.0;
        let (middle, nearly_all, worst) = heard.lateness();
        behind = behind.max(worst + each as f32);
        println!(
            "measured, {source}, {:.1} minutes: {} packets, {:.1} a second, {each:.1} ms of sound each; {} said to hold nothing, {} after a gap, {} with a stamp not to be trusted; {}; the longest wait between two {:.0} ms",
            heard.listened / 60.0,
            heard.packets,
            heard.a_second(),
            heard.silent,
            heard.after_gaps,
            heard.wrong_stamps,
            // A stamp that lies ahead of the packet's arrival says when the sound will be
            // heard, not when it was made.
            if worst < 0.0 {
                format!(
                    "a packet reached this program {:.1} ms BEFORE the moment its first sample is stamped with in the middle, {:.1} ms before for 999 in a thousand and {:.1} ms before at the least",
                    -middle, -nearly_all, -worst
                )
            } else {
                format!(
                    "a packet reached this program {middle:.1} ms after its first sample in the middle, within {nearly_all:.1} ms for 999 in a thousand and {worst:.1} ms at the worst"
                )
            },
            heard.longest_wait
        );
        let (by_packets, by_arrival, by_count) = heard.slow();
        // The difference at every tenth second, as the plan asks for it.
        let mut next = 0.0;
        let every_ten: Vec<String> = heard
            .ahead
            .iter()
            .filter(|(at, _)| {
                let due = *at >= next;
                if due {
                    next += 10.0;
                }
                due
            })
            .map(|(_, ahead)| format!("{ahead:.2}"))
            .collect();
        println!(
            "measured, {source}: its sound card counts {by_packets:+.1} parts in a million slower than Windows' clock by the stamps on its packets, {:+.1} ms in ten minutes; the stamps ahead of the samples counted, every ten seconds, in ms: {}",
            by_packets * 0.6,
            every_ten.join(" ")
        );
        // Two other readings were each held against the stamps at first, as a check that had
        // to agree within ten parts in a million, and over ten minutes they do not: in a
        // source's first minutes they keep Windows' own pace whatever its card does. Over
        // thirty they come together (2026-12-28). So they are said, and nothing is judged
        // by them: a check that fails by the nature of what it compares protects nothing.
        let (early, late) = heard.early_and_late();
        println!(
            "measured, {source}: against the same samples counted, the moments its packets reached this program run {} parts in a million and what Windows calls the stream's own count {}; a packet's stamp lay {early:+.1} ms from its arrival in the first minute and {late:+.1} ms in the last; {} of {} waits ended on more than one packet",
            by_arrival.map_or_else(|| "too few to say".to_string(), |ppm| format!("{ppm:+.1}")),
            by_count.map_or_else(|| "nothing it gives".to_string(), |ppm| format!("{ppm:+.1}")),
            heard.several,
            heard.waits
        );
    }
    println!(
        "the stamps on the packets are the reading the plan asks for; the other two are said beside it and judged by nothing, since in a run of ten minutes they need not agree with it and in one of thirty they come to"
    );
    println!(
        "so a mixer that runs {:.0} ms behind the clock would have had every packet of both; the plan's 3.5 has 100 to 200",
        (behind / 10.0).ceil() * 10.0
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_weighed_at_its_own_strength_and_another_tone_at_nothing() {
        let tone = |turns: f64, level: f64| -> Vec<f32> {
            (0..48_000)
                .map(|n| {
                    (level * (f64::from(n) * turns / 48_000.0 * std::f64::consts::TAU).sin()) as f32
                })
                .collect()
        };
        assert!((strength(&tone(1_000.0, 0.01), 48_000.0, 1_000.0) - 0.01).abs() < 1e-5);
        assert!((strength(&tone(1_000.0, 0.5), 48_000.0, 1_000.0) - 0.5).abs() < 1e-4);
        assert!(strength(&tone(440.0, 0.5), 48_000.0, 1_000.0) < 1e-4);
        assert_eq!(strength(&[], 48_000.0, 1_000.0), 0.0);
        // A fifth as strong is 14 dB under: what Windows does to other sounds for a call.
        let under = 20.0 * (strength(&tone(1_000.0, 0.002), 48_000.0, 1_000.0) / 0.01).log10();
        assert!((under + 13.98).abs() < 0.05, "{under}");
    }

    #[test]
    fn a_clock_that_counts_slow_is_read_as_so_many_parts_in_a_million() {
        // A card that gives 47,997.6 samples for every second of Windows' clock, which it
        // calls 48,000: fifty parts in a million slow. A packet every ten milliseconds.
        let mut heard = Heard::default();
        for packet in 0..60_000u32 {
            let by_stamp = f64::from(packet) * 0.01;
            let by_count = by_stamp * (1.0 - 50e-6);
            heard.ahead.push((by_stamp, (by_stamp - by_count) * 1000.0));
            // It arrives 13 ms after its stamp, and two more for every other packet.
            let by_arrival = by_stamp + 0.002 * f64::from(packet % 2);
            heard
                .arrived_ahead
                .push((by_arrival, (by_arrival - by_count) * 1000.0));
            if packet % 100 == 0 {
                heard.card.push((1_000.0 + by_stamp, by_count));
            }
        }
        let (by_packets, by_arrival, by_count) = heard.slow();
        assert!((by_packets - 50.0).abs() < 0.01, "{by_packets}");
        // The arrivals move about, and say the same of the clock to a part in a million.
        assert!((by_arrival.expect("the arrivals") - 50.0).abs() < 1.0);
        assert!((by_count.expect("the stream's count") - 50.0).abs() < 0.01);
        assert_eq!(Heard::default().slow(), (0.0, None, None));
        // Thirty milliseconds in ten minutes, as the plan reckons it.
        assert!((by_packets * 0.6 - 30.0).abs() < 0.01);
        assert_eq!(slope(&[]), 0.0);
        assert_eq!(slope(&[(1.0, 5.0)]), 0.0);
    }

    #[test]
    fn a_tone_is_weighed_between_two_moments_by_the_packets_stamps() {
        // Two seconds at 48 kHz in packets of 480: silence, then the tone from the second on.
        let mut heard = Heard {
            form: Some(Form::FIXED),
            ..Heard::default()
        };
        for packet in 0..200i64 {
            heard.begins.push((packet * 100_000, heard.samples.len()));
            for n in 0..480 {
                let at = (packet * 480 + n) as f64;
                let loud = if packet >= 100 { 0.01 } else { 0.0 };
                heard
                    .samples
                    .push((loud * (at * TONE / 48_000.0 * std::f64::consts::TAU).sin()) as f32);
            }
        }
        let quiet = heard.tone(0, 10_000_000).expect("a second of sound");
        let loud = heard
            .tone(10_000_000, 20_000_000)
            .expect("a second of sound");
        assert!(quiet < -150.0, "{quiet}");
        assert!((loud + 40.0).abs() < 0.01, "{loud}");
        // Less than a tenth of a second is not weighed, and neither is a time nothing came in.
        assert_eq!(heard.tone(19_900_000, 20_000_000), None);
        assert_eq!(heard.tone(30_000_000, 40_000_000), None);
        assert_eq!((dbs(Some(loud)), dbs(Some(quiet)), dbs(None)).0, "-40.0 dB");
    }

    #[test]
    fn lateness_is_told_in_the_middle_for_nearly_all_and_at_the_worst() {
        let heard = Heard {
            late: (1..=1000).map(|n| n as f32).collect(),
            ..Heard::default()
        };
        assert_eq!(heard.lateness(), (501.0, 1000.0, 1000.0));
        assert!(Heard::default().lateness().0.is_nan());
    }
}
