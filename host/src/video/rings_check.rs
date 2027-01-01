//! The click rings' proof (`--video-rings`), on a desktop nobody sees: a press planted as
//! Windows would tell of one gets a ring's window where it landed, a window that takes no
//! press and is not kept out of a recording; it is gone when its time is over; a press
//! outside the area gets none; and once closed nothing is shown any more.
//!
//! What it cannot show: a real mouse, which such a desktop does not have, and the ring in
//! a recording's pictures. Both are Rotem's to see in one recording of his own.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetWindowDisplayAffinity, GetWindowLongW, IsWindow, GWL_EXSTYLE, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

use super::judge::Tally;
use super::rings::{self, LIFE_MS};
use crate::capture::coords::DesktopRect;

fn until(what: impl Fn() -> bool, ms: u64) -> bool {
    let from = Instant::now();
    while from.elapsed() < Duration::from_millis(ms) {
        if what() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    what()
}

/// The ring at nine moments of its life, side by side, over a dark page and over a light
/// one, at twice the size: a picture for the eye, since no check can say it looks right.
fn strip(folder: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let moments = [0.0, 40.0, 90.0, 140.0, 180.0, 260.0, 340.0, 420.0, 470.0];
    let scale = 2.0;
    let side = rings::side(scale);
    let (width, height) = (side as u32 * moments.len() as u32, side as u32 * 2);
    let mut picture = image::RgbImage::new(width, height);
    let mut pixels = vec![0u8; (side * side * 4) as usize];
    for (n, ms) in moments.iter().enumerate() {
        let Some(look) = rings::look(*ms, scale) else {
            continue;
        };
        rings::paint(&mut pixels, side, &look, scale);
        for (row, page) in [(0u32, [24.0, 24.0, 28.0]), (1, [246.0, 246.0, 246.0])] {
            for y in 0..side {
                for x in 0..side {
                    let at = ((y * side + x) * 4) as usize;
                    let solid = pixels[at + 3] as f64 / 255.0;
                    let mix = |colour: u8, under: f64| {
                        (colour as f64 + under * (1.0 - solid)).round().min(255.0) as u8
                    };
                    picture.put_pixel(
                        n as u32 * side as u32 + x as u32,
                        row * side as u32 + y as u32,
                        image::Rgb([
                            mix(pixels[at + 2], page[0]),
                            mix(pixels[at + 1], page[1]),
                            mix(pixels[at], page[2]),
                        ]),
                    );
                }
            }
        }
    }
    std::fs::create_dir_all(folder).map_err(|err| err.to_string())?;
    let file = folder.join("ring-moments.png");
    picture.save(&file).map_err(|err| err.to_string())?;
    Ok(file)
}

pub fn run(folder: Option<&std::path::Path>) -> i32 {
    let mut tally = Tally::default();
    if let Some(folder) = folder {
        match strip(folder) {
            Ok(file) => println!("the ring at nine moments is drawn in {}", file.display()),
            Err(err) => tally.check(false, &format!("the ring's picture was not written: {err}")),
        }
    }
    let area = DesktopRect {
        x: 100,
        y: 100,
        width: 400,
        height: 300,
    };
    rings::open(area);
    let ready = until(|| rings::plant(-5000, -5000), 3000);
    tally.check(
        ready,
        "with the rings on for an area, a press can be told of",
    );

    println!("=== a press inside the area");
    let press = (300, 250);
    rings::plant(press.0, press.1);
    let stood = until(|| rings::live().len() == 1, 1000);
    let live = rings::live();
    let (window, x, y, side) = live.first().copied().unwrap_or((0, 0, 0, 0));
    let hwnd = HWND(window as *mut core::ffi::c_void);
    let style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32;
    let wants = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0 | WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0;
    let mut affinity = 99u32;
    let asked = unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) }.is_ok();
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(hwnd, &mut name) }.max(0) as usize;
    let class = String::from_utf16_lossy(&name[..length]);
    tally.check(
        stood && x + side / 2 == press.0 && y + side / 2 == press.1 && side >= rings::side(1.0),
        &format!(
            "a ring stands where the press landed: a square of {side} px around {}, {}",
            x + side / 2,
            y + side / 2
        ),
    );
    tally.check(
        stood && class == "ReconClickRing" && style & wants == wants,
        &format!(
            "its window takes no press and no focus and stays on top: {class}, styles {style:#x}"
        ),
    );
    tally.check(
        stood && asked && affinity == 0,
        &format!(
            "it is not kept out of a recording, so the recording shows it: affinity {affinity}"
        ),
    );
    let gone = until(
        || rings::live().is_empty() && !unsafe { IsWindow(Some(hwnd)) }.as_bool(),
        LIFE_MS as u64 + 600,
    );
    tally.check(
        gone,
        "when its time is over the ring and its window are gone",
    );

    println!("=== presses elsewhere, and many at once");
    rings::plant(area.x - 10, area.y + 20);
    rings::plant(area.x + area.width as i32, area.y + 20);
    std::thread::sleep(Duration::from_millis(200));
    tally.check(
        rings::live().is_empty(),
        &format!(
            "a press outside the area, or on its far edge, gets no ring: {} standing",
            rings::live().len()
        ),
    );
    for n in 0..3 {
        rings::plant(area.x + 60 + n * 70, area.y + 60);
    }
    let three = until(|| rings::live().len() == 3, 1000);
    tally.check(
        three,
        &format!(
            "three quick presses stand as three rings: {}",
            rings::live().len()
        ),
    );
    for n in 0..12 {
        rings::plant(area.x + 20 + n * 25, area.y + 150);
    }
    std::thread::sleep(Duration::from_millis(150));
    let most = rings::live().len();
    tally.check(
        most > 3 && most <= 8,
        &format!("a burst of presses never stands as more than eight: {most}"),
    );

    println!("=== closed");
    rings::close();
    let cleared = until(|| rings::live().is_empty(), 2000);
    let deaf = !rings::plant(press.0, press.1);
    std::thread::sleep(Duration::from_millis(200));
    tally.check(
        cleared && deaf && rings::live().is_empty(),
        &format!(
            "with the recording over every ring is gone and a press is told to nobody: cleared {cleared}, told {}",
            !deaf
        ),
    );
    println!("=== a second recording, straight after the first");
    rings::open(area);
    rings::open(area);
    let again = until(|| rings::plant(-5000, -5000), 3000);
    rings::plant(press.0, press.1);
    let one = until(|| rings::live().len() == 1, 1000);
    std::thread::sleep(Duration::from_millis(120));
    let still_one = rings::live().len();
    rings::close();
    let emptied = until(|| rings::live().is_empty(), 2000);
    tally.check(
        again && one && still_one == 1 && emptied,
        &format!(
            "opened again at once, and asked twice, one press is one ring, and it goes with the close: told {again}, {still_one} standing, emptied {emptied}"
        ),
    );
    tally.code()
}
