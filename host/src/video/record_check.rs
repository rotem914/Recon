//! S5.3's part (d): what is on the real screen, into files, and what that costs.
//!
//! `--video-record <folder> --area 1920x1080+240+200 --seconds 60` records that part of the
//! screen as a recording will be: thirty times a second, by the clock, the newest frame or the
//! one before again. It says how far behind the clock it fell and what it took of the
//! processor. What is on the screen is for whoever runs it to put there.
//!
//! With `--steps 15-20,15-26` it makes a file for each, all from the very same pictures, and
//! holds each against what the encoder was given. With `--still` it takes the area to stand
//! still throughout, so whatever moves in a file is the encoder's own doing. With `--clock 8` it
//! takes the page on the screen to write its own clock in the area's bottom left corner, in the
//! cells of `synthetic.rs`, eight pixels each, and reads from every picture of the file which
//! moment of the page it shows. `--card-shrinks` leaves the shrinking of a large area to the
//! card, to lie beside Recon's own. A run for the load has one file: three encoders at once, and
//! pictures read back from the card, are no recording's work.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::FILETIME;
use windows::Win32::Graphics::Dxgi::Common::DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709;
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

use super::boxes::{Kind, Walk};
use super::check::size;
use super::colour::{from_file, Nv12};
use super::frames::{Area, Border, Frames, Options};
use super::judge::Tally;
use super::media::Media;
use super::path::{kept, Card, Container, Converter, Encoder, Shape, Steps, Writer, STEPS};
use super::reader::Reader;
use super::screen_check::until;
use super::synthetic::{number_at, sound_at, CHANNELS};
use crate::capture::coords::{desktop_to_image, DesktopRect};
use crate::capture::screen::WholeVirtualScreen;
use crate::capture::CaptureSource;

/// How long the first frame may take before the display is said to deliver none (3.4).
const PATIENCE: Duration = Duration::from_secs(3);

/// A pixel's brightness further than this from its own is counted as off, of 255.
const OFF: usize = 8;

/// One picture in so many may be dropped: other programs share the machine.
const FEW: usize = 1_000;

/// How many seconds of the file each figure of its sizes covers.
const EACH: usize = 5;

/// What `--video-record` was asked for.
pub struct Wanted {
    folder: PathBuf,
    size: (u32, u32),
    /// The area's corner, from its display's.
    corner: (i32, i32),
    seconds: u32,
    /// What each file's encoder is told.
    steps: Vec<Steps>,
    /// The side of a cell of the page's own clock, in the screen's pixels.
    clock: Option<u32>,
    still: bool,
    /// Leave the shrinking of a large area to the card, to lie beside Recon's own.
    card_shrinks: bool,
}

impl Wanted {
    pub fn from(folder: String, value: impl Fn(&str) -> Option<String>) -> Result<Wanted, String> {
        let number = |text: &str| {
            text.trim()
                .parse::<u32>()
                .map_err(|_| format!("a number is wanted, not {text}"))
        };
        let area = value("--area").ok_or("which area? --area 1920x1080+240+200")?;
        let parts: Vec<&str> = area.split('+').collect();
        let [across, x, y] = parts[..] else {
            return Err(format!("an area is written 1920x1080+240+200, not {area}"));
        };
        Ok(Wanted {
            folder: folder.into(),
            size: size(across)?,
            corner: (number(x)? as i32, number(y)? as i32),
            seconds: number(&value("--seconds").unwrap_or_else(|| "60".to_string()))?,
            steps: value("--steps")
                .unwrap_or_else(|| format!("{}-{}", STEPS.key, STEPS.between))
                .split(',')
                .map(str::parse)
                .collect::<Result<_, _>>()?,
            clock: value("--clock").map(|text| number(&text)).transpose()?,
            still: std::env::args().any(|a| a == "--still"),
            card_shrinks: std::env::args().any(|a| a == "--card-shrinks"),
        })
    }

    fn shape(&self) -> Shape {
        Shape::of(self.size.0, self.size.1)
    }

    fn file(&self, steps: Steps) -> PathBuf {
        self.folder
            .join(format!("{}-{}.mp4", steps.key, steps.between))
    }

    fn compares(&self) -> bool {
        self.steps.len() > 1
    }
}

/// What the recorder remembers of a run, for its files to be held against.
#[derive(Default)]
struct Recorded {
    /// For every tick, whether it took the picture before it again, no frame having come.
    again: Vec<bool>,
    /// For every tick, whether a frame had come since the one before, by the frames' own log and
    /// not by what the recorder took them for.
    came: Vec<bool>,
    /// A picture of every second, as the encoders were given it, and its tick.
    given: Vec<(u32, Nv12)>,
}

pub fn run(wanted: &Wanted) -> i32 {
    let mut tally = Tally::default();
    match Media::start() {
        Ok(media) => {
            if let Err(err) = record(wanted, &media, &mut tally).and_then(|recorded| {
                wanted
                    .steps
                    .iter()
                    .try_for_each(|&steps| judge(wanted, steps, &recorded, &media, &mut tally))
            }) {
                tally.check(false, &err);
            }
            // A thread that has captured never leaves COM (the plan's 3.2).
            std::mem::forget(media);
        }
        Err(why) => tally.check(false, &why.to_string()),
    }
    tally.code()
}

/// How long this program has kept the processor busy so far, all of its threads together.
fn busy() -> Duration {
    let mut times = [FILETIME::default(); 4];
    let [made, gone, kernel, user] = &mut times;
    // It cannot fail for this very process; zeros would only say that nothing was used.
    let _ = unsafe { GetProcessTimes(GetCurrentProcess(), made, gone, kernel, user) };
    let long = |time: &FILETIME| {
        Duration::from_nanos(
            100 * (u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime)),
        )
    };
    long(kernel) + long(user)
}

fn record(wanted: &Wanted, media: &Media, tally: &mut Tally) -> Result<Recorded, String> {
    std::fs::create_dir_all(&wanted.folder).map_err(|err| format!("the folder: {err}"))?;
    let shape = wanted.shape();
    if Encoder::of(shape) != Encoder::Card {
        return Err("an area this small goes through Windows' own encoder, from memory, and this run feeds the card's alone".to_string());
    }
    let corner = Area::of(DesktopRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    })?
    .display_rect;
    let rect = DesktopRect {
        x: corner.x + wanted.corner.0,
        y: corner.y + wanted.corner.1,
        width: wanted.size.0,
        height: wanted.size.1,
    };
    still(rect, &wanted.folder.join("still.png"))?;

    let area = Area::of(rect)?;
    let (card, _) = Card::open_for(media, area.display)?;
    let converter = if wanted.card_shrinks {
        Converter::writing(
            &card,
            wanted.size,
            shape,
            None,
            DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
        )?
    } else {
        Converter::new(&card, wanted.size, shape)?
    };
    let writers = wanted
        .steps
        .iter()
        .map(|&steps| {
            Writer::create(
                &card,
                &wanted.file(steps),
                shape,
                Container::Ordinary,
                steps,
                Encoder::Card,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let frames = Frames::start(
        &card,
        &area,
        Options {
            pointer: true,
            border: Border::AskedOff,
        },
    )?;
    let since = Instant::now();
    while frames.newest().1 == 0 {
        if since.elapsed() > PATIENCE {
            return Err("the display delivers no frames".to_string());
        }
        std::thread::sleep(Duration::from_millis(1));
    }

    let total = wanted.seconds * shape.rate;
    // Whoever puts something on the screen starts at this line.
    println!(
        "recording {}x{} as {}x{}, {total} pictures",
        wanted.size.0, wanted.size.1, shape.width, shape.height
    );
    let mut recorded = Recorded::default();
    let mut last = None;
    let mut seen = 0;
    let mut taken = Vec::new();
    let (mut latest, mut late) = (Duration::ZERO, 0);
    let (mut longest, mut handing) = (Duration::ZERO, Duration::ZERO);
    let (busy_before, epoch, began) = (busy(), Instant::now(), super::frames::now());
    for n in 0..total {
        let tick = epoch + Duration::from_secs_f64(f64::from(n) / f64::from(shape.rate));
        until(tick);
        let behind = tick.elapsed();
        latest = latest.max(behind);
        late += u32::from(behind > Duration::from_millis(5));

        let since = Instant::now();
        taken.push(super::frames::now());
        let (picture, come) = frames.newest();
        let again = last.is_some() && come == seen;
        if !again {
            last = Some(converter.convert(picture, n)?);
            seen = come;
        }
        let first = last.as_ref().ok_or("no picture to hand over")?;
        for (writer, own) in writers
            .iter()
            .zip(std::iter::once(!again).chain(std::iter::repeat(false)))
        {
            // The sample just converted goes to one encoder; every other hand-over is a sample
            // of its own around the same texture.
            if own {
                writer.picture(first)?;
            } else {
                writer.picture(&converter.again(first, n)?)?;
            }
        }
        let (from, to) = (sound_at(n, shape.rate), sound_at(n + 1, shape.rate));
        let silence = vec![0; (to - from) as usize * CHANNELS];
        for writer in &writers {
            writer.sound(from, &silence)?;
        }
        let took = since.elapsed();
        longest = longest.max(took);
        handing += took;
        recorded.again.push(again);
        if wanted.compares() && n % shape.rate == 0 {
            recorded.given.push((n, converter.peek(first)?));
        }
    }
    let wall = epoch.elapsed();
    let busy = (busy() - busy_before).as_secs_f64() / wall.as_secs_f64();
    let ended = super::frames::now();
    let arrivals = frames.arrivals();
    recorded.came = std::iter::once(true)
        .chain(taken.windows(2).map(|two| {
            arrivals
                .iter()
                .any(|arrival| arrival.at > two[0] && arrival.at <= two[1])
        }))
        .collect();
    let stamps: Vec<i64> = arrivals
        .iter()
        .map(|arrival| arrival.stamp)
        .filter(|stamp| (began..ended).contains(stamp))
        .collect();
    drop(frames);
    for writer in writers {
        writer.finish()?;
    }

    let ms = |long: Duration| long.as_secs_f64() * 1000.0;
    let a_second = f64::from(total) / wall.as_secs_f64();
    tally.check(
        (a_second - f64::from(shape.rate)).abs() <= 1.0 && ms(latest) * f64::from(shape.rate) < 1000.0,
        &format!(
            "fed by the clock: {total} pictures in {:.2} s, {a_second:.2} a second; the latest {:.1} ms after its tick and {late} more than 5; a picture took {:.2} ms to convert and hand over, {:.1} at the most",
            wall.as_secs_f64(),
            ms(latest),
            ms(handing) / f64::from(total.max(1)),
            ms(longest),
        ),
    );
    let gap = stamps
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .max()
        .unwrap_or(0);
    println!(
        "the display handed over {} frames, {:.1} a second, {:.1} ms apart at the most; {} ticks had no new one and took the picture before again",
        stamps.len(),
        stamps.len() as f64 / wall.as_secs_f64(),
        gap as f64 / 10_000.0,
        recorded.again.iter().filter(|&&again| again).count(),
    );
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get());
    println!(
        "this program kept {:.1}% of one of the processor's {cores} threads busy, {:.2}% of the whole",
        busy * 100.0,
        busy * 100.0 / cores as f64
    );
    Ok(recorded)
}

/// The still capture of the same place, the way Recon takes one, to lie beside the recording.
fn still(rect: DesktopRect, file: &Path) -> Result<(), String> {
    let frame = WholeVirtualScreen
        .freeze()
        .map_err(|err| format!("a still capture: {err}"))?;
    let inside = desktop_to_image(frame.geometry, rect)
        .map_err(|why| format!("the area inside the still capture: {why:?}"))?;
    let rgba = frame
        .crop(inside)
        .ok_or("the area cut from the still capture")?;
    image::RgbaImage::from_raw(rect.width, rect.height, rgba)
        .ok_or("the still capture as a picture")?
        .save(file)
        .map_err(|err| format!("the still capture written: {err}"))
}

/// A picture as a file holds it, written as an ordinary one.
pub(super) fn png(held: &Nv12, file: &Path) -> Result<(), String> {
    image::RgbImage::from_fn(held.width, held.height, |x, y| {
        let (light, cb, cr) = held.held(x, y);
        let (r, g, b) = from_file((f64::from(light), f64::from(cb), f64::from(cr)));
        image::Rgb([r, g, b].map(|one| one.round().clamp(0.0, 255.0) as u8))
    })
    .save(file)
    .map_err(|err| format!("{} written: {err}", file.display()))
}

/// How far the brightnesses of two pictures lie from each other, pixel by pixel: how many are
/// the same, how many are one apart, and so on.
struct Apart([u64; 256]);

impl Apart {
    fn none() -> Apart {
        Apart([0; 256])
    }

    fn add(&mut self, one: &Nv12, other: &Nv12) {
        for (sum, more) in self.0.iter_mut().zip(one.apart(other)) {
            *sum += more;
        }
    }

    fn off(&self) -> u64 {
        self.0[OFF + 1..].iter().sum()
    }

    fn furthest(&self) -> usize {
        self.0.iter().rposition(|&many| many > 0).unwrap_or(0)
    }

    /// The usual measure of what an encoder lost, in decibels: above 45 an eye is hard put to
    /// find it.
    fn decibels(&self) -> f64 {
        let (mut squares, mut pixels) = (0.0, 0.0);
        for (far, &many) in self.0.iter().enumerate() {
            squares += (far * far) as f64 * many as f64;
            pixels += many as f64;
        }
        10.0 * (219.0f64.powi(2) * pixels / squares).log10()
    }
}

fn judge(
    wanted: &Wanted,
    steps: Steps,
    recorded: &Recorded,
    media: &Media,
    tally: &mut Tally,
) -> Result<(), String> {
    let shape = wanted.shape();
    let file = wanted.file(steps);
    let walk = Walk::of(&file)?;
    let track = walk.track(Kind::Pictures).ok_or("a track of pictures")?;
    println!("=== steps {steps}: {}", file.display());
    let lengths: Vec<u64> = track
        .samples
        .iter()
        .map(|sample| u64::from(sample.length))
        .collect();
    let minute = lengths.iter().sum::<u64>() as f64 / 1e6 * 60.0 / f64::from(wanted.seconds);
    println!(
        "its pictures take {minute:.2} MB a minute, {:.2} GB an hour; kB in each {EACH} seconds: {}",
        minute * 0.06,
        lengths
            .chunks(EACH * shape.rate as usize)
            .map(|some| format!("{:.0}", some.iter().sum::<u64>() as f64 / 1e3))
            .collect::<Vec<_>>()
            .join(" ")
    );
    tally.check(
        lengths.len() == recorded.again.len(),
        &format!(
            "every tick is a picture in the file: {} for {}",
            lengths.len(),
            recorded.again.len()
        ),
    );
    if !wanted.compares() && wanted.clock.is_none() {
        return Ok(());
    }

    let (width, height) = kept(wanted.size.0, wanted.size.1);
    let place = |x: u32, y: u32| {
        let scaled = |at: u32, file: u32, area: u32| {
            ((f64::from(at) + 0.5) * f64::from(file) / f64::from(area)) as u32
        };
        (
            scaled(x, shape.width, width),
            scaled(y, shape.height, height),
        )
    };
    let reader = Reader::open(media, &file)?;
    let mut before: Option<Nv12> = None;
    let mut lost = Apart::none();
    // What moves in a picture that should have stayed: at the key frames, and at the others.
    let (mut keys, mut others) = (Vec::new(), Vec::new());
    let mut moments = Vec::new();
    let mut n = 0;
    while let Some(picture) = reader.picture()? {
        let held = picture.held;
        if let Some(unit) = wanted.clock {
            moments.push(number_at((0, height - 4 * unit), unit, |x, y| {
                let (x, y) = place(x, y);
                held.brightness(x, y)
            }));
        }
        if let Some((at, given)) = recorded.given.iter().find(|(at, _)| *at == n) {
            lost.add(given, &held);
            if *at == shape.rate {
                png(given, &wanted.folder.join("given.png"))?;
                png(&held, &file.with_extension("png"))?;
            }
        }
        let stood = wanted.still || recorded.again.get(n as usize) == Some(&true);
        if let (true, Some(before)) = (stood, &before) {
            let mut moved = Apart::none();
            moved.add(before, &held);
            if track.samples[n as usize].key {
                keys.push(moved);
            } else {
                others.push(moved);
            }
        }
        before = Some(held);
        n += 1;
    }
    if wanted.compares() {
        println!(
            "against what the encoder was given, in {} pictures: {:.1} dB; {:.3}% of the pixels are off by more than {OFF}, the furthest by {}",
            recorded.given.len(),
            lost.decibels(),
            lost.off() as f64 * 100.0 / lost.0.iter().sum::<u64>().max(1) as f64,
            lost.furthest()
        );
        let said = |moved: &[Apart]| {
            format!(
                "{} pictures, {} pixels moved by more than {OFF} in the worst of them, the furthest by {}",
                moved.len(),
                moved.iter().map(Apart::off).max().unwrap_or(0),
                moved.iter().map(Apart::furthest).max().unwrap_or(0)
            )
        };
        println!(
            "while the screen stood still: at the key frames, {}; at the others, {}",
            said(&keys),
            said(&others)
        );
    }
    if wanted.clock.is_some() {
        moment(&moments, &recorded.came, shape.rate, tally);
    }
    Ok(())
}

/// Holds the moments the pictures show, in the page's own milliseconds, against their ticks.
fn moment(moments: &[Option<u32>], came: &[bool], rate: u32, tally: &mut Tally) {
    let read: Vec<(usize, u32)> = moments
        .iter()
        .enumerate()
        .filter_map(|(n, moment)| moment.map(|moment| (n, moment)))
        .collect();
    tally.check(
        read.len() == moments.len() && !read.is_empty(),
        &format!(
            "every picture shows one whole moment of the page: {} of {} say theirs",
            read.len(),
            moments.len()
        ),
    );
    let (steps, same, passed) = steps(moments, came, rate);
    let picture = 1000.0 / f64::from(rate);
    let ages = || {
        read.iter()
            .map(|&(n, moment)| n as f64 * picture - f64::from(moment))
    };
    tally.check(
        steps > 0 && (same + passed) * FEW <= steps,
        &format!(
            "no picture was dropped, or one in {FEW}: of {steps} steps from a picture to the next with a new frame at both, {same} show nothing new and {passed} pass over a whole picture; the oldest picture is {:.1} ms older for its tick than the youngest",
            ages().fold(f64::NEG_INFINITY, f64::max) - ages().fold(f64::INFINITY, f64::min)
        ),
    );
}

/// How many steps there are from one picture to the next, how many of them show the very same
/// moment again, and how many are longer than two pictures, so that one is missing between. The
/// page writes its moment far more often than a picture is taken, and Windows hands the screen
/// over twice for every picture, so an even run has steps of half a picture to one and a half.
/// Where no frame had come at either end the screen itself stood still, and nothing is judged.
fn steps(moments: &[Option<u32>], came: &[bool], rate: u32) -> (usize, usize, usize) {
    let long: Vec<i64> = moments
        .windows(2)
        .zip(came.windows(2))
        .filter(|(_, came)| came[0] && came[1])
        .filter_map(|(two, _)| Some(i64::from(two[1]?) - i64::from(two[0]?)))
        .collect();
    (
        long.len(),
        long.iter().filter(|&&step| step <= 0).count(),
        long.iter()
            .filter(|&&step| step * i64::from(rate) > 2_050)
            .count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_shown_twice_and_one_passed_over_are_each_counted_and_an_uneven_run_is_not() {
        let shown = |moments: &[u32]| {
            let moments: Vec<Option<u32>> = moments.iter().copied().map(Some).collect();
            steps(&moments, &vec![true; moments.len()], 30)
        };
        assert_eq!(shown(&[100, 133, 150, 200, 233]), (4, 0, 0));
        // The third picture is the second again, and the fourth makes up for it.
        assert_eq!(shown(&[100, 133, 133, 200, 233]), (4, 1, 0));
        // One picture's worth of the page is nowhere.
        assert_eq!(shown(&[100, 133, 202, 235]), (3, 0, 1));
        // The screen stood still at the third: that is its own doing and nobody's loss.
        let stood = [Some(100), Some(133), Some(133), Some(200), Some(233)];
        assert_eq!(
            steps(&stood, &[true, true, false, true, true], 30),
            (2, 0, 0)
        );
        assert_eq!(
            steps(&[Some(100), None, Some(170)], &[true; 3], 30),
            (0, 0, 0)
        );
    }
}
