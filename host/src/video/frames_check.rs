//! S5.2's gate: the screen's frames with no encoder behind them, read back and measured.
//!
//! `--video-frames` runs it and says each finding in a line, on the screen and in a file
//! beside the program, so a run started by hand can be read afterwards. `--video-look` is for
//! a person's eye: it holds one capture open for ten seconds, set as a recording will be,
//! for the line Windows may draw around the screen.
//!
//! The run puts three small coloured windows on the display, moves the pointer onto one of
//! them for a moment and puts it back, and lets Windows draw its border for a second.

use std::time::{Duration, Instant};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, EnumDisplaySettingsW, FillRect, GdiFlush, GetDC, ReleaseDC,
    SetDIBitsToDevice, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    BLENDFUNCTION, DEVMODEW, DIB_RGB_COLORS, ENUM_CURRENT_SETTINGS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, LoadCursorW,
    PeekMessageW, RegisterClassExW, SetCursorPos, SetWindowDisplayAffinity, ShowWindow,
    TranslateMessage, UpdateLayeredWindow, IDC_ARROW, MA_NOACTIVATE, MSG, PM_REMOVE,
    SW_SHOWNOACTIVATE, ULW_ALPHA, WDA_EXCLUDEFROMCAPTURE, WINDOW_EX_STYLE, WM_MOUSEACTIVATE,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use super::frames::{frequency, now, Area, Arrival, Border, Frames, Options};
use super::media::Media;
use super::path::Card;
use crate::capture::coords::{desktop_to_image, DesktopRect};
use crate::capture::display::monitors;
use crate::capture::screen::WholeVirtualScreen;
use crate::capture::CaptureSource;
use crate::scrolling::draw::Canvas;

type Rgb = (u8, u8, u8);

/// Colours no desktop is likely to hold, one for each window.
const SEEN: Rgb = (10, 200, 30);
const HIDDEN: Rgb = (230, 20, 220);
const HIDDEN_LAYERED: Rgb = (20, 210, 230);

/// The area the gate captures, from its display's top left, and the windows inside it.
const AREA: (i32, i32, u32, u32) = (240, 200, 960, 540);
const WINDOW: (u32, u32) = (200, 120);

/// Says each line on the screen, keeps it for the file, and counts what did not hold.
#[derive(Default)]
struct Report {
    lines: Vec<String>,
    failed: usize,
}

impl Report {
    fn say(&mut self, line: String) {
        println!("{line}");
        self.lines.push(line);
    }

    fn check(&mut self, holds: bool, what: &str) {
        self.say(format!("{} {what}", if holds { "pass" } else { "FAIL" }));
        if !holds {
            self.failed += 1;
        }
    }

    /// Written beside the program, so a run by hand can be read afterwards.
    fn keep(&self, name: &str) {
        if let Ok(program) = std::env::current_exe() {
            let _ = std::fs::write(program.with_file_name(name), self.lines.join("\n") + "\n");
        }
    }
}

/// Lets the windows of this thread hear what Windows tells them.
pub(super) fn pump() {
    unsafe {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// Waits, with the windows kept alive and `each` done every two milliseconds or so.
pub(super) fn wait(milliseconds: u64, mut each: impl FnMut()) {
    let until = Instant::now() + Duration::from_millis(milliseconds);
    while Instant::now() < until {
        pump();
        each();
        std::thread::sleep(Duration::from_millis(2));
    }
}

unsafe extern "system" fn marker_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// A small window of one flat colour, on top of everything, taking no focus.
pub(super) struct Marker {
    window: HWND,
    rect: DesktopRect,
    /// What Windows said when asked to keep it out of captures; `None` when it was not asked.
    kept_out: Option<bool>,
}

impl Marker {
    /// `layered` is the kind with its own transparency, as the scrolling capture's bar is
    /// drawn; the other kind is an ordinary painted window.
    pub(super) fn show(
        rect: DesktopRect,
        colour: Rgb,
        layered: bool,
        keep_out: bool,
    ) -> Result<Marker, String> {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(marker_proc),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: w!("ReconVideoMarker"),
                ..Default::default()
            };
            // Registering twice is harmless.
            RegisterClassExW(&class);
            let window = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | if layered {
                        WS_EX_LAYERED
                    } else {
                        WINDOW_EX_STYLE(0)
                    },
                w!("ReconVideoMarker"),
                PCWSTR::null(),
                WS_POPUP,
                rect.x,
                rect.y,
                rect.width as i32,
                rect.height as i32,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .map_err(|err| format!("a marker window: {err}"))?;
            let marker = Marker {
                window,
                rect,
                kept_out: keep_out
                    .then(|| SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE).is_ok()),
            };
            if layered {
                let mut canvas = Canvas::new(rect.width as i32, rect.height as i32)
                    .ok_or("a picture for the layered marker")?;
                for pixel in canvas.pixels().as_chunks_mut::<4>().0 {
                    pixel.copy_from_slice(&[colour.2, colour.1, colour.0, 255]);
                }
                UpdateLayeredWindow(
                    window,
                    None,
                    None,
                    Some(&SIZE {
                        cx: canvas.width,
                        cy: canvas.height,
                    }),
                    Some(canvas.dc),
                    Some(&POINT { x: 0, y: 0 }),
                    COLORREF(0),
                    Some(&BLENDFUNCTION {
                        BlendOp: AC_SRC_OVER as u8,
                        BlendFlags: 0,
                        SourceConstantAlpha: 255,
                        AlphaFormat: AC_SRC_ALPHA as u8,
                    }),
                    ULW_ALPHA,
                )
                .map_err(|err| format!("the layered marker drawn: {err}"))?;
            }
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            if !layered {
                marker.fill(colour);
            }
            pump();
            Ok(marker)
        }
    }

    /// Paints the whole window in one colour, at once.
    fn fill(&self, colour: Rgb) {
        unsafe {
            let dc = GetDC(Some(self.window));
            let brush = CreateSolidBrush(COLORREF(
                u32::from(colour.0) | u32::from(colour.1) << 8 | u32::from(colour.2) << 16,
            ));
            FillRect(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: self.rect.width as i32,
                    bottom: self.rect.height as i32,
                },
                brush,
            );
            let _ = DeleteObject(brush.into());
            ReleaseDC(Some(self.window), dc);
        }
    }

    /// Puts a whole picture in the window, at once: blue, green, red and alpha, top row first.
    pub(super) fn paint(&self, bgra: &[u8]) {
        let (width, height) = (self.rect.width, self.rect.height);
        assert_eq!(bgra.len(), width as usize * height as usize * 4);
        let said = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let dc = GetDC(Some(self.window));
            SetDIBitsToDevice(
                dc,
                0,
                0,
                width,
                height,
                0,
                0,
                0,
                height,
                bgra.as_ptr().cast(),
                &said,
                DIB_RGB_COLORS,
            );
            ReleaseDC(Some(self.window), dc);
            // Windows keeps drawing back for a while unless told not to.
            let _ = GdiFlush();
        }
    }

    fn middle(&self) -> (i32, i32) {
        (
            self.rect.x + self.rect.width as i32 / 2,
            self.rect.y + self.rect.height as i32 / 2,
        )
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.window);
        }
    }
}

/// Where the pointer was, put back there when this is let go, however the run ends.
pub(super) struct PointerBack(Option<POINT>);

impl PointerBack {
    pub(super) fn now() -> PointerBack {
        let mut at = POINT::default();
        PointerBack(unsafe { GetCursorPos(&mut at) }.is_ok().then_some(at))
    }
}

impl Drop for PointerBack {
    fn drop(&mut self) {
        if let Some(at) = self.0 {
            let _ = unsafe { SetCursorPos(at.x, at.y) };
        }
    }
}

/// A picture read back, whichever way its bytes are ordered, with a desktop place for its
/// top left, so a pixel is asked for by where it was on the desktop.
struct Seen {
    bytes: Vec<u8>,
    rect: DesktopRect,
    /// Where red is among a pixel's four bytes: 2 for the card's order, 0 for the GDI copy's.
    red: usize,
}

impl Seen {
    fn at(&self, x: i32, y: i32) -> Rgb {
        let column = (x - self.rect.x) as usize;
        let row = (y - self.rect.y) as usize;
        let pixel = &self.bytes[(row * self.rect.width as usize + column) * 4..][..4];
        (pixel[self.red], pixel[1], pixel[2 - self.red])
    }

    fn is(&self, x: i32, y: i32, colour: Rgb) -> bool {
        near(self.at(x, y), colour)
    }

    /// The pixels along the picture's four edges, every sixteenth, at one depth from the edge.
    fn ring(&self, depth: i32) -> Vec<Rgb> {
        let (left, top) = (self.rect.x, self.rect.y);
        let (right, bottom) = (
            left + self.rect.width as i32 - 1,
            top + self.rect.height as i32 - 1,
        );
        let mut ring = Vec::new();
        for x in (left..=right).step_by(16) {
            ring.push(self.at(x, top + depth));
            ring.push(self.at(x, bottom - depth));
        }
        for y in (top..=bottom).step_by(16) {
            ring.push(self.at(left + depth, y));
            ring.push(self.at(right - depth, y));
        }
        ring
    }

    fn save(&self, name: &str) -> Option<std::path::PathBuf> {
        let mut rgba = self.bytes.clone();
        if self.red == 2 {
            for pixel in rgba.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        for pixel in rgba.as_chunks_mut::<4>().0 {
            pixel[3] = 255;
        }
        let path = std::env::current_exe().ok()?.with_file_name(name);
        image::RgbaImage::from_raw(self.rect.width, self.rect.height, rgba)?
            .save(&path)
            .ok()?;
        Some(path)
    }
}

/// Within six of a colour on every channel: exact on an ordinary display, and still itself
/// through the small shifts a managed one makes.
fn near(a: Rgb, b: Rgb) -> bool {
    let close = |a: u8, b: u8| a.abs_diff(b) <= 6;
    close(a.0, b.0) && close(a.1, b.1) && close(a.2, b.2)
}

/// The yellow Windows draws its capture border in, and what is close enough to it.
fn border_yellow(colour: Rgb) -> bool {
    colour.0 >= 200 && colour.1 >= 140 && colour.2 <= 90
}

/// The colour most of the outermost pixels have, and how many of them have it.
fn commonest(seen: &Seen) -> (Rgb, usize) {
    let mut counted = std::collections::HashMap::new();
    for colour in seen.ring(0) {
        *counted.entry(colour).or_insert(0usize) += 1;
    }
    counted
        .into_iter()
        .max_by_key(|&(colour, count)| (count, colour))
        .unwrap_or(((0, 0, 0), 0))
}

/// How many of the pixels within six of the edge are border yellow, and of how many.
fn yellow(seen: &Seen) -> (usize, usize) {
    let ring: Vec<Rgb> = (0..6).flat_map(|depth| seen.ring(depth)).collect();
    (
        ring.iter().filter(|&&c| border_yellow(c)).count(),
        ring.len(),
    )
}

/// The area of the screen as a GDI copy has it, the still capture's own way.
fn gdi_copy(rect: DesktopRect) -> Result<Seen, String> {
    let frame = WholeVirtualScreen
        .freeze()
        .map_err(|err| format!("a GDI copy of the screen: {err}"))?;
    let inside = desktop_to_image(frame.geometry, rect)
        .map_err(|why| format!("the area inside the GDI copy: {why:?}"))?;
    Ok(Seen {
        bytes: frame.crop(inside).ok_or("the area cut from the GDI copy")?,
        rect,
        red: 0,
    })
}

/// The area as the capture has it now.
fn captured(frames: &Frames, rect: DesktopRect) -> Result<Seen, String> {
    Ok(Seen {
        bytes: frames.picture()?,
        rect,
        red: 2,
    })
}

/// Keeps the screen changing until `enough` frames have come since the call, or three
/// seconds have gone. A screen that stands still sends no frame at all.
fn until_frames(frames: &Frames, seen: &Marker, enough: usize) -> usize {
    let before = frames.arrivals().len();
    let since = Instant::now();
    let mut flip = false;
    while frames.arrivals().len() < before + enough && since.elapsed() < Duration::from_secs(3) {
        flip = !flip;
        seen.fill(if flip {
            (SEEN.0, SEEN.1, SEEN.2 + 2)
        } else {
            SEEN
        });
        pump();
        std::thread::sleep(Duration::from_millis(4));
    }
    // The last thing painted is the colour itself, and a frame of it has to arrive.
    seen.fill((SEEN.0, SEEN.1, SEEN.2 + 2));
    seen.fill(SEEN);
    wait(150, || {});
    frames.arrivals().len() - before
}

fn milliseconds(ticks: i64) -> f64 {
    ticks as f64 / 10_000.0
}

fn spread(mut values: Vec<f64>) -> String {
    if values.is_empty() {
        return "none".to_string();
    }
    values.sort_by(f64::total_cmp);
    format!(
        "{:.2} at the least, {:.2} in the middle, {:.2} at the most",
        values[0],
        values[values.len() / 2],
        values[values.len() - 1]
    )
}

/// The display's own rate, as Windows has it set.
fn refresh_of(display: DesktopRect) -> Option<u32> {
    let device = monitors().into_iter().find(|m| m.rect == display)?.device;
    let name = HSTRING::from(device);
    let mut mode = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe { EnumDisplaySettingsW(PCWSTR(name.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode) }
        .as_bool()
        .then_some(mode.dmDisplayFrequency)
}

/// `--video-frames`.
pub fn run() -> i32 {
    let mut report = Report::default();
    let hdr = !crate::platform::hdr_on().is_empty();
    match Media::start() {
        Ok(media) => {
            if let Err(err) = gate(&mut report, hdr, &media) {
                report.check(false, &err);
            }
            // As the product will: the capture's thread never leaves COM once it has
            // captured (the plan's 3.2), whichever way the run ended.
            std::mem::forget(media);
        }
        Err(why) => report.check(false, &why.to_string()),
    }
    report.keep(if hdr {
        "s52-frames-hdr-on.log"
    } else {
        "s52-frames-hdr-off.log"
    });
    i32::from(report.failed > 0)
}

fn gate(report: &mut Report, hdr: bool, media: &Media) -> Result<(), String> {
    for display in crate::platform::displays() {
        report.say(format!("display: {}", display.line()));
    }
    report.say(format!(
        "Windows' clock makes {} steps a second",
        frequency()
    ));

    // The display that holds the desktop's own corner.
    let display = Area::of(DesktopRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    })?;
    let whole = display.display_rect;
    if whole.width < 1280 || whole.height < 800 {
        return Err(format!(
            "the gate wants a display of 1280 by 800 at the least, not {}x{}",
            whole.width, whole.height
        ));
    }
    let rect = DesktopRect {
        x: whole.x + AREA.0,
        y: whole.y + AREA.1,
        width: AREA.2,
        height: AREA.3,
    };
    let area = Area::of(rect)?;
    let place = |n: i32| DesktopRect {
        x: rect.x + 40 + n * 240,
        y: rect.y + 40,
        width: WINDOW.0,
        height: WINDOW.1,
    };

    let before = yellow(&gdi_copy(whole)?);
    let opening = Instant::now();
    let (card, card_name) = Card::open_for(media, area.display)?;
    report.say(format!(
        "getting ready: the card opened, {:.1} ms",
        opening.elapsed().as_secs_f64() * 1000.0
    ));
    report.say(format!(
        "the display is {}x{}, {} Hz, driven by {card_name}",
        whole.width,
        whole.height,
        refresh_of(whole).map_or("an unknown number of".to_string(), |hz| hz.to_string())
    ));

    let seen = Marker::show(place(0), SEEN, false, false)?;
    let hidden = Marker::show(place(1), HIDDEN, false, true)?;
    let hidden_layered = Marker::show(place(2), HIDDEN_LAYERED, true, true)?;
    wait(200, || {});

    // The area, the crop, and the windows kept out.
    let quiet = Options {
        pointer: false,
        border: Border::AskedOff,
    };
    {
        let frames = Frames::start(&card, &area, quiet)?;
        for (what, took) in &frames.ready {
            report.say(format!("getting ready: {what}, {took:.1} ms"));
        }
        report.check(
            frames.pinned,
            "Windows' capture library is pinned, to stay loaded for good",
        );
        let arrived = until_frames(&frames, &seen, 3);
        let first = frames.arrivals().first().copied();
        report.check(
            arrived >= 3,
            &match first {
                Some(first) => format!(
                    "frames come to a program with no package: the first {:.1} ms after the start",
                    milliseconds(first.at - frames.started)
                ),
                None => {
                    "frames come to a program with no package: none in three seconds".to_string()
                }
            },
        );
        let picture = captured(&frames, rect)?;
        let (x, y) = (seen.rect.x, seen.rect.y);
        let (right, bottom) = (x + WINDOW.0 as i32 - 1, y + WINDOW.1 as i32 - 1);
        let (across, down) = seen.middle();
        let on_the_pixel = picture.is(x, down, SEEN)
            && !picture.is(x - 1, down, SEEN)
            && picture.is(right, down, SEEN)
            && !picture.is(right + 1, down, SEEN)
            && picture.is(across, y, SEEN)
            && !picture.is(across, y - 1, SEEN)
            && picture.is(across, bottom, SEEN)
            && !picture.is(across, bottom + 1, SEEN);
        report.check(
            on_the_pixel,
            "the area is cut on the exact pixel: the plain window's four edges are where it was put, and one pixel out is not it",
        );
        let copy = gdi_copy(rect)?;
        report.check(
            copy.is(across, down, SEEN),
            "a GDI copy of the screen sees the plain window too",
        );
        for (marker, colour, name) in [
            (&hidden, HIDDEN, "an ordinary window"),
            (
                &hidden_layered,
                HIDDEN_LAYERED,
                "a window with its own transparency",
            ),
        ] {
            let (across, down) = marker.middle();
            report.check(
                marker.kept_out == Some(true),
                &format!("Windows takes the keep-out flag on {name}"),
            );
            report.check(
                !picture.is(across, down, colour),
                &format!(
                    "{name} kept out is not in the frames: {:?} is there",
                    picture.at(across, down)
                ),
            );
            report.check(
                !copy.is(across, down, colour),
                &format!(
                    "{name} kept out is not in a GDI copy: {:?} is there",
                    copy.at(across, down)
                ),
            );
        }
        if let Some(path) = picture.save("s52-area.png") {
            report.say(format!("the area as captured: {}", path.display()));
        }
    }

    // The pointer.
    {
        let _back = PointerBack::now();
        let (across, down) = seen.middle();
        let _ = unsafe { SetCursorPos(across, down) };
        wait(150, || {});
        let mut counts = Vec::new();
        for pointer in [true, false] {
            let frames = Frames::start(&card, &area, Options { pointer, ..quiet })?;
            if pointer {
                report.say(format!(
                    "getting ready a second time: {:.1} ms in all",
                    frames.ready.iter().map(|(_, took)| took).sum::<f64>()
                ));
            }
            until_frames(&frames, &seen, 3);
            let picture = captured(&frames, rect)?;
            let mut not_the_window = 0;
            for y in down - 4..down + 36 {
                for x in across - 4..across + 36 {
                    not_the_window += usize::from(!picture.is(x, y, SEEN));
                }
            }
            counts.push(not_the_window);
        }
        report.check(
            counts[0] > 20 && counts[1] == 0,
            &format!(
                "the pointer is in the frames when switched on and not when switched off: {} and {} pixels of it",
                counts[0], counts[1]
            ),
        );
    }

    // The border.
    let display_area = Area::of(whole)?;
    report.say(format!(
        "the border, with no capture running: {} of {} edge pixels of a GDI copy are border yellow",
        before.0, before.1
    ));
    let mut kept = None;
    for (border, name) in [
        (Border::Left, "left as Windows has it"),
        (Border::Off, "switched off, nothing asked"),
        (Border::AskedOff, "asked for, then switched off"),
    ] {
        let frames = Frames::start(&card, &display_area, Options { border, ..quiet })?;
        wait(900, || {});
        until_frames(&frames, &seen, 3);
        let in_frames = captured(&frames, whole)?;
        let in_copy = gdi_copy(whole)?;
        let (framed, copied) = (yellow(&in_frames), yellow(&in_copy));
        let (edge_framed, edge_copied) = (commonest(&in_frames), commonest(&in_copy));
        report.say(format!(
            "the border {name}: Windows said {} to the request and {} to the switch; the session then says it is {}",
            frames.border.asked.as_deref().unwrap_or("nothing, not asked"),
            frames.border.switched.as_deref().unwrap_or("nothing, not switched"),
            match frames.border.required {
                Some(true) => "required",
                Some(false) => "not required",
                None => "unknown",
            }
        ));
        report.say(format!(
            "  border yellow at the screen's edge: {} of {} pixels in the frames, {} of {} in a GDI copy of the screen",
            framed.0, framed.1, copied.0, copied.1
        ));
        report.say(format!(
            "  the outermost pixels' commonest colour: {:?} on {} of them in the frames, {:?} on {} in the GDI copy",
            edge_framed.0, edge_framed.1, edge_copied.0, edge_copied.1
        ));
        if border != Border::Left {
            report.check(
                frames.border.required == Some(false),
                &format!("the border {name}: the switch is taken"),
            );
            report.check(
                framed.0 <= before.0,
                &format!("the border {name}: none of it is in the frames"),
            );
        }
        if border == Border::AskedOff {
            kept = Some(in_frames);
        }
    }
    if let Some(path) = kept.and_then(|picture| {
        picture.save(if hdr {
            "s52-display-hdr-on.png"
        } else {
            "s52-display-hdr-off.png"
        })
    }) {
        report.say(format!("the whole display as captured: {}", path.display()));
    }

    // How many frames a second, and whose clock they are on.
    {
        let frames = Frames::start(&card, &area, quiet)?;
        until_frames(&frames, &seen, 1);
        let from = frames.arrivals().len();
        let mut n = 0u8;
        wait(3000, || {
            n = n.wrapping_add(1);
            seen.fill((SEEN.0, SEEN.1, n));
        });
        let moving: Vec<Arrival> = frames.arrivals().split_off(from);
        seen.fill(SEEN);
        wait(300, || {});
        let from = frames.arrivals().len();
        wait(3000, || {});
        let still = frames.arrivals().len() - from;
        let gaps: Vec<f64> = moving
            .windows(2)
            .map(|pair| milliseconds(pair[1].stamp - pair[0].stamp))
            .collect();
        report.say(format!(
            "on a moving screen, the update interval left alone: {:.1} frames a second; between two frames, in ms: {}",
            moving.len() as f64 / 3.0,
            spread(gaps.clone())
        ));
        report.say(format!(
            "with this program's own windows still for three seconds: {still} frames, whatever else on the screen moved"
        ));
        report.check(
            moving.len() >= 60,
            "a moving screen sends twenty frames a second at the least",
        );
        report.check(
            gaps.iter().all(|&gap| gap > 0.0),
            "every frame's own time is later than the one before it",
        );
        // A frame's own time is when the display shows it, which the measurement of 2026-12-27
        // found a little AFTER the handler hears of it: by one picture of the display at most.
        let ahead = refresh_of(whole).map_or(20.0, |hz| 1000.0 / f64::from(hz.max(1)) + 1.0);
        let late: Vec<f64> = moving
            .iter()
            .map(|arrival| milliseconds(arrival.at - arrival.stamp))
            .collect();
        report.say(format!(
            "a frame reaches the handler, in ms after its own time: {}",
            spread(late.clone())
        ));
        report.check(
            !late.is_empty() && late.iter().all(|&ms| (-ahead..250.0).contains(&ms)),
            &format!(
                "a frame's own time is on Windows' clock, in ten-millionths of a second: never more than one picture of the display ahead of it, {ahead:.1} ms, never a quarter of a second behind"
            ),
        );
        report.check(
            moving.iter().all(|a| {
                a.copied && (a.width as u32, a.height as u32) == (whole.width, whole.height)
            }),
            "every frame is the whole display and holds the area",
        );
        report.say(format!("Windows' clock now: {}", now()));
    }

    Ok(())
}

/// `--video-look`: one capture of the whole display held open for ten seconds, set as a
/// recording will be, the border asked off, for a person to see whether the screen's edge is
/// clean. It says first what Windows answered, since with Windows' own setting switched off
/// the border stays whatever is asked.
pub fn look() -> i32 {
    let held = |media: &Media| -> Result<(), String> {
        let display = Area::of(
            Area::of(DesktopRect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            })?
            .display_rect,
        )?;
        let (card, _) = Card::open_for(media, display.display)?;
        let frames = Frames::start(
            &card,
            &display,
            Options {
                pointer: false,
                border: Border::AskedOff,
            },
        )?;
        let answer = frames.border.asked.as_deref().unwrap_or("nothing");
        println!("Asked to leave the border off, Windows said: {answer}");
        if answer != "allowed" {
            println!(
                "Windows' setting \"Let desktop apps turn off the screenshot border\" is off, so the border will stay. Switch it on and run this again."
            );
        }
        println!("For ten seconds from now: is there an orange line around the screen?");
        wait(10_000, || {});
        drop(frames);
        println!("Over. Clean, or orange?");
        Ok(())
    };
    let media = match Media::start() {
        Ok(media) => media,
        Err(why) => {
            println!("FAIL {why}");
            return 1;
        }
    };
    let held = held(&media);
    std::mem::forget(media);
    match held {
        Ok(()) => 0,
        Err(err) => {
            println!("FAIL {err}");
            1
        }
    }
}
