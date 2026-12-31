//! The outline and the bar of a recording a person makes (the plan's 3.10; step S5.11).
//!
//! Both are windows of the host's own, on a thread of their own: on top, taking no focus,
//! so the application being recorded keeps it, Escape included; and asked to be kept out of
//! screen copies, so neither is in the file whatever they lie over. The flag is set once,
//! its answer is read, and the windows are never hidden and shown while a recording runs.
//!
//! The outline is four thin windows, not one large one: a window kept out of the capture
//! still counts as covering what is under it, and a browser stops painting a page it
//! believes covered (3.10).
//!
//! The bar is the scrolling capture's kind of window: its own picture, handed whole to
//! Windows, which the gate of S5.4 found absent from the frames and from a screen copy on
//! this build of Windows. It shows what `session::shown` says and nothing of its own.
//!
//! The notice is a third window of the same kind (C36, Rotem's answer of 2026-12-30): when
//! the microphone goes in the middle of a recording, a small pill at the bottom right says
//! so until it is back, or until it is pressed away. Windows' own notification would be in
//! the video where the area covers that corner, and Do Not Disturb would hide it.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::Mutex;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, GetMonitorInfoW, MonitorFromPoint, AC_SRC_ALPHA, AC_SRC_OVER,
    BLENDFUNCTION, HBRUSH, HFONT, HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, KillTimer,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassExW, SetLayeredWindowAttributes,
    SetTimer, SetWindowDisplayAffinity, SetWindowPos, ShowWindow, TranslateMessage,
    UpdateLayeredWindow, IDC_ARROW, LWA_ALPHA, MA_NOACTIVATE, MSG, SWP_NOACTIVATE, SWP_NOSIZE,
    SWP_NOZORDER, SW_SHOWNOACTIVATE, ULW_ALPHA, WDA_EXCLUDEFROMCAPTURE, WINDOW_EX_STYLE, WM_APP,
    WM_DESTROY, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_TIMER,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use super::session::{self, Shown, Sound};
use super::sound::Source;
use crate::capture::coords::DesktopRect;
use crate::capture::display::monitors;
use crate::magnifier::scaled;
use crate::scrolling::draw::{self, Canvas, Line, WHITE_RGB};

/// How often the bar looks at the recording: its time, its sound, its state.
const TICK_MS: u32 = 66;
const TICK: usize = 1;
/// The recording is over: the windows go.
const WM_OVER: u32 = WM_APP + 1;

/// The outline (Rotem, 2026-12-30): the capture's light blue, the dashed line's, as one
/// even solid border around the area being recorded. Its width is not stated, so
/// provisional (`project-os/Design.md`): the scrolling capture's frame's 2 px.
const OUTLINE_RGB: (u8, u8, u8) = (0x00, 0xB9, 0xF7);
const OUTLINE_PX: i32 = 2;

/// The bar (Rotem, 2026-12-30): a pill, elegant and clean, in the brand's blue, its icons
/// white. Read as the logo's blue and the design system's white. Everything else is not
/// stated, so provisional: the scrolling capture's bar's sizes, 56 px tall with 40 px
/// buttons 8 px apart, its text 24 px from the left in the magnifier's face, the same 24 px
/// up from the taskbar; a button under the pointer on a lighter disc; a sound that is
/// switched off dimmed and struck through, one that cannot be had in the bar's amber.
const PILL_RGB: (u8, u8, u8) = (0x2D, 0x41, 0xD7);
const AMBER_RGB: (u8, u8, u8) = (0xFF, 0xB8, 0x4D);
const BAR_HEIGHT_PX: i32 = 56;
const BUTTON_PX: i32 = 40;
const PAD_LEFT_PX: i32 = 24;
const PAD_RIGHT_PX: i32 = 8;
const TEXT_GAP_PX: i32 = 12;
const BUTTON_GAP_PX: i32 = 4;
const GROUP_GAP_PX: i32 = 8;
const ANSWER_PAD_PX: i32 = 18;
const RISE_PX: i32 = 24;
/// How much of white lies over the pill under the pointer, on an answer's button, on the
/// level's track, and in an icon that is switched off or cannot be pressed.
const HOT: f64 = 0.16;
const ANSWER: f64 = 0.16;
const ANSWER_HOT: f64 = 0.30;
const TRACK: f64 = 0.28;
const DIM: f64 = 0.45;
/// The level: 3 px wide and 16 tall beside its icon, full at the loudest a sound can be
/// and empty 48 decibels under it.
const LEVEL_W_PX: i32 = 3;
const LEVEL_H_PX: i32 = 16;
const LEVEL_FLOOR_DB: f32 = -48.0;
/// How much of the level stays from one look to the next, so it falls and does not flicker.
const LEVEL_FALL: f32 = 0.72;

/// The notice (Rotem, 2026-12-30): Recon's own, a small blue pill like the bar, at the
/// bottom right, never in the video. Its words, the microphone's icon in the bar's amber
/// before them, 16 px from the pill's left and 10 px from the words, and the bar's own
/// 24 px from the display's right and from the taskbar are not stated, so provisional.
const TEXT_GONE: &str = "The microphone is gone";
const NOTICE_PAD_PX: i32 = 16;
const NOTICE_ICON_PX: i32 = 20;
const NOTICE_GAP_PX: i32 = 10;
const NOTICE_PAD_RIGHT_PX: i32 = 24;

const TEXT_ASK: &str = "Throw this recording away?";
const TEXT_YES: &str = "Throw away";
const TEXT_NO: &str = "Keep";
/// The narrowest the time's place is, so the bar does not twitch as the digits change.
const TEXT_NARROWEST: &str = "00:00";

/// What on the bar can be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Pause,
    Stop,
    Microphone,
    Computer,
    /// X: asks whether to throw the recording away.
    Throw,
    /// The two answers to that question.
    Yes,
    No,
}

/// The bar as laid out for what it shows: its size, where its text starts and how wide its
/// place is, and each control's rectangle, x, y, width, height.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub width: i32,
    pub height: i32,
    text_x: i32,
    slot: i32,
    pub controls: Vec<(Control, (i32, i32, i32, i32))>,
}

/// The recording's length as the bar writes it: minutes and seconds, and hours once there
/// is one.
pub fn clock(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// The text that stands at the bar's left.
fn text_of(shown: &Shown) -> String {
    if shown.asking {
        TEXT_ASK.to_string()
    } else {
        shown.word.clone().unwrap_or_else(|| clock(shown.seconds))
    }
}

/// Lays the bar out from the widths of its texts: the text, then Pause and Stop, the two
/// sounds, and X; or, while the question stands, the question and its two answers, the
/// one that keeps the recording where X was, so a second press of X keeps it.
fn lay_out(scale: u32, asking: bool, text: i32, narrowest: i32, yes: i32, no: i32) -> Layout {
    let s = |px: i32| scaled(px, scale);
    let (height, button) = (s(BAR_HEIGHT_PX), s(BUTTON_PX));
    let top = (height - button) / 2;
    let text_x = s(PAD_LEFT_PX);
    let slot = text.max(if asking { 0 } else { narrowest });
    let mut x = text_x + slot + s(TEXT_GAP_PX);
    let mut controls = Vec::new();
    if asking {
        for (control, width) in [(Control::Yes, yes), (Control::No, no)] {
            let width = width + 2 * s(ANSWER_PAD_PX);
            controls.push((control, (x, top, width, button)));
            x += width + s(GROUP_GAP_PX);
        }
        x -= s(GROUP_GAP_PX);
    } else {
        for (control, gap) in [
            (Control::Pause, BUTTON_GAP_PX),
            (Control::Stop, GROUP_GAP_PX),
            (Control::Microphone, BUTTON_GAP_PX),
            (Control::Computer, GROUP_GAP_PX),
            (Control::Throw, 0),
        ] {
            controls.push((control, (x, top, button, button)));
            x += button + s(gap);
        }
    }
    Layout {
        width: x + s(PAD_RIGHT_PX),
        height,
        text_x,
        slot,
        controls,
    }
}

fn layout(face: HFONT, scale: u32, shown: &Shown) -> Layout {
    let wide = |text: &str| draw::measure(face, text).0;
    lay_out(
        scale,
        shown.asking,
        wide(&text_of(shown)),
        wide(TEXT_NARROWEST),
        wide(TEXT_YES),
        wide(TEXT_NO),
    )
}

/// Which control a point of the bar is on. None while the file is being closed: nothing
/// can be pressed then.
fn control_at(layout: &Layout, ending: bool, x: i32, y: i32) -> Option<Control> {
    if ending {
        return None;
    }
    layout
        .controls
        .iter()
        .find(|(_, (left, top, width, height))| {
            x >= *left && x < left + width && y >= *top && y < top + height
        })
        .map(|(control, _)| *control)
}

/// The outline's four sides, top, bottom, left, right: outside the area wherever the
/// display has room for them, and where it has none, on the area's own edge. With each,
/// whether it lies inside the area, where only the keep-out flag holds it out of the file.
pub fn outline(area: DesktopRect, display: DesktopRect, t: i32) -> [(DesktopRect, bool); 4] {
    let (right, bottom) = (area.x + area.width as i32, area.y + area.height as i32);
    let (display_right, display_bottom) = (
        display.x + display.width as i32,
        display.y + display.height as i32,
    );
    let top_inside = area.y - t < display.y;
    let bottom_inside = bottom + t > display_bottom;
    let left_inside = area.x - t < display.x;
    let right_inside = right + t > display_right;
    let left = if left_inside { area.x } else { area.x - t };
    let far = if right_inside { right } else { right + t };
    let across = (far - left).max(0) as u32;
    let side = |x: i32| DesktopRect {
        x,
        y: area.y,
        width: t.max(0) as u32,
        height: area.height,
    };
    let lying = |y: i32| DesktopRect {
        x: left,
        y,
        width: across,
        height: t.max(0) as u32,
    };
    [
        (
            lying(if top_inside { area.y } else { area.y - t }),
            top_inside,
        ),
        (
            lying(if bottom_inside { bottom - t } else { bottom }),
            bottom_inside,
        ),
        (side(left), left_inside),
        (
            side(if right_inside { right - t } else { right }),
            right_inside,
        ),
    ]
}

fn overlap(a: (i32, i32, i32, i32), area: DesktopRect) -> bool {
    a.0 < area.x + area.width as i32
        && a.0 + a.2 > area.x
        && a.1 < area.y + area.height as i32
        && a.1 + a.3 > area.y
}

/// Where the bar goes (D5): its middle across and its top, in desktop pixels. In the bottom
/// middle of the display's working area, above the taskbar, whatever the area is. Only
/// where Windows would not keep it out of screen copies and it would lie over the area
/// does it go to the top middle; with no room there either it stays, and is in the file.
pub fn place(
    work: DesktopRect,
    area: DesktopRect,
    size: (i32, i32),
    kept_out: bool,
    rise: i32,
) -> (i32, i32) {
    let centre = work.x + work.width as i32 / 2;
    let usual = work.y + work.height as i32 - rise - size.1;
    let over = |top: i32| overlap((centre - size.0 / 2, top, size.0, size.1), area);
    let upper = work.y + rise;
    if kept_out || !over(usual) || over(upper) {
        (centre, usual)
    } else {
        (centre, upper)
    }
}

/// How far down from a box's top a line of the face goes so that its digits stand in the
/// middle of the box. This face's line is far taller than its digits, as the magnifier
/// found, so a line centred by its own height stands too high beside the icons. Read off a
/// digit drawn once: its first and last inked rows.
fn text_top(face: HFONT, height: i32) -> i32 {
    let (w, h) = draw::measure(face, "0");
    let centred = (height - h) / 2;
    let Some(mut probe) = Canvas::new(w, h) else {
        return centred;
    };
    probe.round_rect(0, 0, w, h, 0, (0, 0, 0));
    probe.text(face, 0, 0, "0", (255, 255, 255), (0, 0, w, h));
    let pixels = probe.pixels().to_vec();
    let inked = |y: &i32| (0..w).any(|x| pixels[((y * w + x) * 4 + 1) as usize] > 0x60);
    match ((0..h).find(inked), (0..h).rev().find(inked)) {
        (Some(first), Some(last)) => (height - (last + 1 - first)) / 2 - first,
        _ => centred,
    }
}

/// One colour laid over another by a fraction.
fn mix(from: (u8, u8, u8), to: (u8, u8, u8), fraction: f64) -> (u8, u8, u8) {
    let one = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * fraction).round() as u8;
    (one(from.0, to.0), one(from.1, to.1), one(from.2, to.2))
}

/// A filled shape with straight sides, smooth at its edges: each pixel by how much of it
/// the shape covers, read at sixteen points. It lies on pixels already filled solid.
fn polygon(canvas: &mut Canvas, points: &[(f64, f64)], (r, g, b): (u8, u8, u8)) {
    let inside = |px: f64, py: f64| {
        let mut inside = false;
        let mut j = points.len() - 1;
        for i in 0..points.len() {
            let ((xi, yi), (xj, yj)) = (points[i], points[j]);
            if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
                inside = !inside;
            }
            j = i;
        }
        inside
    };
    let bound = |pick: fn(f64, f64) -> f64, start: f64, axis: fn(&(f64, f64)) -> f64| {
        points.iter().map(axis).fold(start, pick)
    };
    let (x0, x1) = (
        bound(f64::min, f64::MAX, |p| p.0).floor() as i32,
        bound(f64::max, f64::MIN, |p| p.0).ceil() as i32,
    );
    let (y0, y1) = (
        bound(f64::min, f64::MAX, |p| p.1).floor() as i32,
        bound(f64::max, f64::MIN, |p| p.1).ceil() as i32,
    );
    let (width, height) = (canvas.width, canvas.height);
    let pixels = canvas.pixels();
    for y in y0.max(0)..y1.min(height) {
        for x in x0.max(0)..x1.min(width) {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    if inside(
                        x as f64 + (sx as f64 + 0.5) / 4.0,
                        y as f64 + (sy as f64 + 0.5) / 4.0,
                    ) {
                        hits += 1;
                    }
                }
            }
            if hits == 0 {
                continue;
            }
            let cover = hits as f64 / 16.0;
            let at = ((y * width + x) * 4) as usize;
            for (offset, colour) in [(0, b), (1, g), (2, r)] {
                let under = pixels[at + offset] as f64;
                pixels[at + offset] = (colour as f64 * cover + under * (1.0 - cover)).round() as u8;
            }
        }
    }
}

/// An arc as short straight lines: around a centre, from one angle to another in degrees,
/// 0 pointing right and 90 down.
fn arc(centre: (f64, f64), radius: f64, from: f64, to: f64) -> Vec<Line> {
    const STEPS: usize = 10;
    let at = |step: usize| {
        let angle = (from + (to - from) * step as f64 / STEPS as f64).to_radians();
        (
            centre.0 + radius * angle.cos(),
            centre.1 + radius * angle.sin(),
        )
    };
    (0..STEPS).map(|step| (at(step), at(step + 1))).collect()
}

/// The microphone's icon around a point: its body, the arc that holds it, and its foot.
fn microphone(canvas: &mut Canvas, (x, y): (f64, f64), f: f64, ink: (u8, u8, u8)) {
    let whole = |v: f64| v.round() as i32;
    canvas.round_rect(
        whole(x - 3.0 * f),
        whole(y - 9.0 * f),
        whole(6.0 * f),
        whole(11.0 * f),
        whole(3.0 * f),
        ink,
    );
    let mut lines = arc((x, y - 1.5 * f), 6.0 * f, 0.0, 180.0);
    lines.push(((x, y + 4.5 * f), (x, y + 8.0 * f)));
    lines.push(((x - 3.5 * f, y + 8.0 * f), (x + 3.5 * f, y + 8.0 * f)));
    canvas.lines(&lines, (1.6 * f).max(1.0), ink);
}

/// The notice's size at a scale, from the width of its words.
fn notice_size(scale: u32, words: i32) -> (i32, i32) {
    let s = |px: i32| scaled(px, scale);
    (
        s(NOTICE_PAD_PX) + s(NOTICE_ICON_PX) + s(NOTICE_GAP_PX) + words + s(NOTICE_PAD_RIGHT_PX),
        s(BAR_HEIGHT_PX),
    )
}

/// Where the notice goes: the bottom right of the display's working area, as far from its
/// right edge and from the taskbar as the bar is from the taskbar.
pub fn notice_place(work: DesktopRect, size: (i32, i32), rise: i32) -> (i32, i32) {
    (
        work.x + work.width as i32 - rise - size.0,
        work.y + work.height as i32 - rise - size.1,
    )
}

/// The notice's picture: the bar's pill, the microphone in amber, and the words.
fn notice_picture(face: HFONT, scale: u32) -> Option<Canvas> {
    let s = |px: i32| scaled(px, scale);
    let (width, height) = notice_size(scale, draw::measure(face, TEXT_GONE).0);
    let mut canvas = Canvas::new(width, height)?;
    canvas.round_rect(0, 0, width, height, height / 2, PILL_RGB);
    microphone(
        &mut canvas,
        (
            (s(NOTICE_PAD_PX) + s(NOTICE_ICON_PX) / 2) as f64,
            height as f64 / 2.0,
        ),
        scale as f64 / 100.0,
        AMBER_RGB,
    );
    let text_x = s(NOTICE_PAD_PX) + s(NOTICE_ICON_PX) + s(NOTICE_GAP_PX);
    let (text_width, _) = draw::measure(face, TEXT_GONE);
    let button = s(BUTTON_PX);
    canvas.text(
        face,
        text_x,
        text_top(face, height),
        TEXT_GONE,
        WHITE_RGB,
        (text_x, (height - button) / 2, text_width, button),
    );
    Some(canvas)
}

/// What the bar draws from: what the recording shows, the level as the bar lets it fall,
/// and what is under the pointer.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    text: String,
    paused: bool,
    ending: bool,
    asking: bool,
    /// For each sound: on, cannot be had, and its level in steps of the level's height.
    sounds: [(bool, bool, i32); 2],
    hot: Option<Control>,
}

/// How much of the level's height a sound fills, of 1.
fn level_fraction(level: f32) -> f32 {
    if level <= 0.0 {
        return 0.0;
    }
    (1.0 - 20.0 * level.log10() / LEVEL_FLOOR_DB).clamp(0.0, 1.0)
}

fn drawn(shown: &Shown, levels: [f32; 2], hot: Option<Control>, scale: u32) -> Drawn {
    let steps = scaled(LEVEL_H_PX, scale) as f32;
    let sound = |sound: Sound, level: f32| {
        (
            sound.on,
            sound.missing,
            (level_fraction(level) * steps).round() as i32,
        )
    };
    Drawn {
        text: text_of(shown),
        paused: shown.paused,
        ending: shown.ending,
        asking: shown.asking,
        sounds: [
            sound(shown.microphone, levels[0]),
            sound(shown.computer, levels[1]),
        ],
        hot,
    }
}

/// The bar's picture.
fn picture(layout: &Layout, face: HFONT, scale: u32, what: &Drawn) -> Option<Canvas> {
    let mut canvas = Canvas::new(layout.width, layout.height)?;
    let f = scale as f64 / 100.0;
    canvas.round_rect(
        0,
        0,
        layout.width,
        layout.height,
        layout.height / 2,
        PILL_RGB,
    );
    let white = if what.ending {
        mix(PILL_RGB, WHITE_RGB, DIM)
    } else {
        WHITE_RGB
    };
    let stroke = (1.6 * f).max(1.0);

    for (control, (x, y, width, height)) in layout.controls.iter().copied() {
        let hot = what.hot == Some(control) && !what.ending;
        let answer = matches!(control, Control::Yes | Control::No);
        let ground = match (answer, hot) {
            (true, true) => mix(PILL_RGB, WHITE_RGB, ANSWER_HOT),
            (true, false) => mix(PILL_RGB, WHITE_RGB, ANSWER),
            (false, true) => mix(PILL_RGB, WHITE_RGB, HOT),
            (false, false) => PILL_RGB,
        };
        if answer || hot {
            canvas.round_rect(x, y, width, height, height / 2, ground);
        }
        let (cx, cy) = (
            x as f64 + width as f64 / 2.0,
            y as f64 + height as f64 / 2.0,
        );
        let whole = |v: f64| v.round() as i32;
        match control {
            Control::Pause if what.paused => polygon(
                &mut canvas,
                &[
                    (cx - 4.0 * f, cy - 7.0 * f),
                    (cx - 4.0 * f, cy + 7.0 * f),
                    (cx + 7.5 * f, cy),
                ],
                white,
            ),
            Control::Pause => {
                for left in [cx - 6.0 * f, cx + 2.0 * f] {
                    canvas.round_rect(
                        whole(left),
                        whole(cy - 7.0 * f),
                        whole(4.0 * f),
                        whole(14.0 * f),
                        whole(f),
                        white,
                    );
                }
            }
            Control::Stop => canvas.round_rect(
                whole(cx - 7.0 * f),
                whole(cy - 7.0 * f),
                whole(14.0 * f),
                whole(14.0 * f),
                whole(3.0 * f),
                white,
            ),
            Control::Throw => {
                let arm = 5.5 * f;
                canvas.lines(
                    &[
                        ((cx - arm, cy - arm), (cx + arm, cy + arm)),
                        ((cx - arm, cy + arm), (cx + arm, cy - arm)),
                    ],
                    (2.0 * f).max(1.0),
                    white,
                );
            }
            Control::Microphone | Control::Computer => {
                let (on, missing, level) = what.sounds[(control == Control::Computer) as usize];
                let ink = match (what.ending, missing, on) {
                    (true, _, _) | (false, false, false) => mix(ground, WHITE_RGB, DIM),
                    (false, true, _) => AMBER_RGB,
                    (false, false, true) => WHITE_RGB,
                };
                // The icon a little left of the middle, its level to its right.
                let ix = cx - 4.0 * f;
                if control == Control::Microphone {
                    microphone(&mut canvas, (ix, cy), f, ink);
                } else {
                    polygon(
                        &mut canvas,
                        &[
                            (ix - 7.0 * f, cy - 3.0 * f),
                            (ix - 4.0 * f, cy - 3.0 * f),
                            (ix + 0.5 * f, cy - 7.0 * f),
                            (ix + 0.5 * f, cy + 7.0 * f),
                            (ix - 4.0 * f, cy + 3.0 * f),
                            (ix - 7.0 * f, cy + 3.0 * f),
                        ],
                        ink,
                    );
                    let mut lines = arc((ix + 0.5 * f, cy), 3.5 * f, -50.0, 50.0);
                    lines.extend(arc((ix + 0.5 * f, cy), 7.0 * f, -50.0, 50.0));
                    canvas.lines(&lines, stroke, ink);
                }
                if !on {
                    // Struck through: the stroke, on a wider one of the ground's colour.
                    let strike = [((ix - 8.0 * f, cy - 8.0 * f), (ix + 8.0 * f, cy + 8.0 * f))];
                    canvas.lines(&strike, stroke + 3.0 * f, ground);
                    canvas.lines(&strike, stroke, ink);
                } else {
                    let (w, h) = (scaled(LEVEL_W_PX, scale), scaled(LEVEL_H_PX, scale));
                    let (left, top) = (whole(cx + 9.0 * f), whole(cy) - h / 2);
                    canvas.round_rect(left, top, w, h, w / 2, mix(ground, WHITE_RGB, TRACK));
                    let filled = level.clamp(0, h);
                    if filled > 0 && !missing && !what.ending {
                        canvas.round_rect(
                            left,
                            top + h - filled,
                            w,
                            filled,
                            (w / 2).min(filled / 2),
                            WHITE_RGB,
                        );
                    }
                }
            }
            Control::Yes | Control::No => {
                let text = if control == Control::Yes {
                    TEXT_YES
                } else {
                    TEXT_NO
                };
                let (text_width, _) = draw::measure(face, text);
                canvas.text(
                    face,
                    x + (width - text_width) / 2,
                    y + text_top(face, height),
                    text,
                    WHITE_RGB,
                    // The text's own place: wider than the button's straight middle.
                    (x + (width - text_width) / 2, y, text_width, height),
                );
            }
        }
    }

    // The text, on the pill's own solid fill, which the text call needs.
    let (_, top, _, button) = layout.controls.first().map_or((0, 0, 0, 0), |c| c.1);
    canvas.text(
        face,
        layout.text_x,
        text_top(face, layout.height),
        &what.text,
        white,
        (layout.text_x, top, layout.slot, button),
    );
    Some(canvas)
}

/// The bar and the outline as they stand on screen, for whoever checks them: the bar's
/// window and rectangle, Windows' answer to keeping it out of screen copies, each control's
/// place inside it, and each side of the outline with whether it is shown.
#[derive(Clone, Debug)]
pub struct Status {
    pub hwnd: isize,
    pub rect: (i32, i32, i32, i32),
    pub kept_out: bool,
    pub controls: Vec<(Control, (i32, i32, i32, i32))>,
    pub outline: Vec<(DesktopRect, bool)>,
    /// The notice that the microphone is gone, while it is up: its window and rectangle.
    pub notice: Option<(isize, (i32, i32, i32, i32))>,
}

static STATUS: Mutex<Option<Status>> = Mutex::new(None);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The checks' planted fault: the bar is not asked to be kept out of screen copies.
static SHOWN: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "stage0-checks")]
pub fn plant_shown() {
    SHOWN.store(true, Ordering::SeqCst);
}

pub fn status() -> Option<Status> {
    STATUS.lock().ok()?.clone()
}

struct Bar {
    hwnd: HWND,
    outline: Vec<HWND>,
    sides: Vec<(DesktopRect, bool)>,
    brush: HBRUSH,
    face: HFONT,
    scale: u32,
    kept_out: bool,
    /// The bar's middle across, and its top: where it was put, or dragged to.
    centre: i32,
    top: i32,
    layout: Layout,
    shown: Shown,
    levels: [f32; 2],
    hot: Option<Control>,
    pressed: Option<Control>,
    /// The point of the bar the pointer holds while it is dragged.
    held: Option<(i32, i32)>,
    tracking: bool,
    last: Option<Drawn>,
    /// The display's working area and the area recorded, for the notice's place.
    work: DesktopRect,
    area: DesktopRect,
    /// The notice that the microphone is gone, while it is up, and whether this loss of
    /// it was pressed away.
    notice: Option<(HWND, (i32, i32, i32, i32))>,
    pressed_away: bool,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

/// The outline and the bar come up for a recording of this area, on a thread of their own,
/// and stay until the recording is over.
pub fn open(area: DesktopRect) {
    let spawned = std::thread::Builder::new()
        .name("recon-recording-bar".to_string())
        .spawn(move || unsafe { run(area) });
    if spawned.is_err() {
        crate::log("recording: no thread for the bar; the tray's Stop still stops it");
    }
}

/// The recording is over: the windows go. One that has not come up yet goes at its first
/// look, finding no recording.
pub fn close() {
    let hwnd = WINDOW.load(Ordering::SeqCst);
    if hwnd != 0 {
        let _ = unsafe { PostMessageW(Some(HWND(hwnd as *mut _)), WM_OVER, WPARAM(0), LPARAM(0)) };
    }
}

unsafe fn register_classes(brush: HBRUSH) {
    let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    for (name, proc, background) in [
        (
            w!("ReconRecordingBar"),
            bar_proc as unsafe extern "system" fn(_, _, _, _) -> _,
            HBRUSH::default(),
        ),
        (w!("ReconRecordingOutline"), outline_proc, brush),
        (w!("ReconRecordingNotice"), notice_proc, HBRUSH::default()),
    ] {
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: instance.into(),
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
            hbrBackground: background,
            lpszClassName: name,
            ..Default::default()
        };
        // Registering twice is harmless, as it is for the overlay: the first one stands.
        unsafe { RegisterClassExW(&class) };
    }
}

unsafe fn make_window(
    class: PCWSTR,
    more: WINDOW_EX_STYLE,
    (x, y, width, height): (i32, i32, i32, i32),
) -> Option<HWND> {
    let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | more,
            class,
            PCWSTR::null(),
            WS_POPUP,
            x,
            y,
            width,
            height,
            None,
            None,
            Some(instance.into()),
            None,
        )
    }
    .ok()
    .filter(|hwnd| !hwnd.is_invalid())
}

fn rect_of(rect: RECT) -> DesktopRect {
    DesktopRect {
        x: rect.left,
        y: rect.top,
        width: (rect.right - rect.left).max(0) as u32,
        height: (rect.bottom - rect.top).max(0) as u32,
    }
}

/// The display a point is on, or the nearest: its whole rectangle and its working area,
/// the part the taskbar leaves.
fn display_at(x: i32, y: i32) -> Option<(DesktopRect, DesktopRect)> {
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(monitor, &mut info) }
        .as_bool()
        .then(|| (rect_of(info.rcMonitor), rect_of(info.rcWork)))
}

/// The display an area's middle is on: its whole rectangle, its working area, and its scale.
fn display_of(area: DesktopRect) -> Option<(DesktopRect, DesktopRect, u32)> {
    let (display, work) = display_at(
        area.x + area.width as i32 / 2,
        area.y + area.height as i32 / 2,
    )?;
    let scale = monitors()
        .into_iter()
        .find(|m| m.rect == display)
        .map_or(100, |m| m.scale_percent);
    Some((display, work, scale))
}

/// The working area and the scale of the display an area is on, for whoever checks where
/// the bar was put.
pub fn work_area(area: DesktopRect) -> Option<(DesktopRect, u32)> {
    display_of(area).map(|(_, work, scale)| (work, scale))
}

unsafe fn run(area: DesktopRect) {
    let Some((display, work, scale)) = display_of(area) else {
        crate::log("recording: the area is on no display; no bar, the tray's Stop stops it");
        return;
    };
    let Some(shown) = session::shown() else {
        return;
    };
    let brush = unsafe {
        CreateSolidBrush(COLORREF(
            OUTLINE_RGB.0 as u32 | (OUTLINE_RGB.1 as u32) << 8 | (OUTLINE_RGB.2 as u32) << 16,
        ))
    };
    unsafe { register_classes(brush) };
    let face = crate::magnifier::font(scale);
    let layout = layout(face, scale, &shown);

    let Some(hwnd) = (unsafe {
        make_window(
            w!("ReconRecordingBar"),
            WINDOW_EX_STYLE(0),
            (0, 0, layout.width, layout.height),
        )
    }) else {
        crate::log("recording: the bar's window could not be made; the tray's Stop stops it");
        return;
    };
    // Asked once, and its answer read (3.10).
    let kept_out = !SHOWN.load(Ordering::SeqCst)
        && unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) }.is_ok();
    let (centre, top) = place(
        work,
        area,
        (layout.width, layout.height),
        kept_out,
        scaled(RISE_PX, scale),
    );
    let in_the_file = !kept_out
        && overlap(
            (centre - layout.width / 2, top, layout.width, layout.height),
            area,
        );

    // The outline: a side outside the area is in no recording of it; one that had to go
    // inside is shown only where Windows keeps it out.
    let sides = outline(area, display, scaled(OUTLINE_PX, scale));
    let mut windows = Vec::new();
    let mut shown_sides = Vec::new();
    for (side, inside) in sides {
        let made = unsafe {
            make_window(
                w!("ReconRecordingOutline"),
                WS_EX_TRANSPARENT,
                (side.x, side.y, side.width as i32, side.height as i32),
            )
        };
        let mut up = false;
        if let Some(window) = made {
            let out = unsafe { SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE) }.is_ok();
            if out || !inside {
                let _ = unsafe { SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA) };
                let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
                windows.push(window);
                up = true;
            } else {
                let _ = unsafe { DestroyWindow(window) };
            }
        }
        shown_sides.push((side, up));
    }
    crate::log(&format!(
        "recording: the bar is up at the display's {}, {}; the outline has {} of 4 sides{}",
        if top < work.y + work.height as i32 / 2 {
            "top middle"
        } else {
            "bottom middle"
        },
        match (kept_out, in_the_file) {
            (true, _) => "kept out of screen copies",
            (false, false) => "NOT kept out of screen copies by Windows, and clear of the area",
            (false, true) =>
                "NOT kept out of screen copies by Windows, and over the area: it is in the recording",
        },
        windows.len(),
        if shown_sides.iter().any(|(_, up)| !up) {
            ", the rest left out so they are not in the recording"
        } else {
            ""
        }
    ));

    BAR.with(|cell| {
        *cell.borrow_mut() = Some(Bar {
            hwnd,
            outline: windows,
            sides: shown_sides,
            brush,
            face,
            scale,
            kept_out,
            centre,
            top,
            layout,
            shown,
            levels: [0.0; 2],
            hot: None,
            pressed: None,
            held: None,
            tracking: false,
            last: None,
            work,
            area,
            notice: None,
            pressed_away: false,
        });
    });
    WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
    redraw();
    let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    unsafe { SetTimer(Some(hwnd), TICK, TICK_MS, None) };

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    let _ = WINDOW.compare_exchange(hwnd.0 as isize, 0, Ordering::SeqCst, Ordering::SeqCst);
    if let Ok(mut status) = STATUS.lock() {
        if status.as_ref().is_some_and(|s| s.hwnd == hwnd.0 as isize) {
            *status = None;
        }
    }
    if let Some(bar) = BAR.with(|cell| cell.borrow_mut().take()) {
        unsafe {
            if !bar.face.is_invalid() {
                let _ = DeleteObject(HGDIOBJ(bar.face.0));
            }
            let _ = DeleteObject(HGDIOBJ(bar.brush.0));
        }
    }
}

/// Draws the bar as it stands, where what it shows has changed, and hands the picture to
/// Windows as the window's own. Its middle stays where it is when its width changes.
fn redraw() {
    BAR.with(|cell| {
        let Ok(mut borrowed) = cell.try_borrow_mut() else {
            return;
        };
        let Some(bar) = borrowed.as_mut() else {
            return;
        };
        let what = drawn(&bar.shown, bar.levels, bar.hot, bar.scale);
        if bar.last.as_ref() == Some(&what) {
            return;
        }
        bar.layout = layout(bar.face, bar.scale, &bar.shown);
        let Some(canvas) = picture(&bar.layout, bar.face, bar.scale, &what) else {
            return;
        };
        bar.last = Some(what);
        let at = (bar.centre - bar.layout.width / 2, bar.top);
        unsafe { show_picture(bar.hwnd, at, &canvas) };
        publish(bar);
    });
}

fn publish(bar: &Bar) {
    if let Ok(mut status) = STATUS.lock() {
        *status = Some(Status {
            hwnd: bar.hwnd.0 as isize,
            rect: (
                bar.centre - bar.layout.width / 2,
                bar.top,
                bar.layout.width,
                bar.layout.height,
            ),
            kept_out: bar.kept_out,
            controls: bar.layout.controls.clone(),
            outline: bar.sides.clone(),
            notice: bar.notice.map(|(hwnd, rect)| (hwnd.0 as isize, rect)),
        });
    }
}

/// The notice comes up when the microphone goes, and goes when it is back, when it was
/// pressed away, or when the recording is ending. One that Windows will not keep out of
/// screen copies is shown only clear of the area.
fn notice(bar: &mut Bar) {
    let gone = bar.shown.microphone.missing && !bar.shown.ending;
    if !bar.shown.microphone.missing {
        bar.pressed_away = false;
    }
    let wanted = gone && !bar.pressed_away;
    if !wanted {
        if let Some((window, _)) = bar.notice.take() {
            let _ = unsafe { DestroyWindow(window) };
            publish(bar);
        }
        return;
    }
    if bar.notice.is_some() {
        return;
    }
    let Some(canvas) = notice_picture(bar.face, bar.scale) else {
        return;
    };
    let size = (canvas.width, canvas.height);
    let at = notice_place(bar.work, size, scaled(RISE_PX, bar.scale));
    let rect = (at.0, at.1, size.0, size.1);
    let Some(window) =
        (unsafe { make_window(w!("ReconRecordingNotice"), WINDOW_EX_STYLE(0), rect) })
    else {
        return;
    };
    let kept_out = !SHOWN.load(Ordering::SeqCst)
        && unsafe { SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE) }.is_ok();
    if !kept_out && overlap(rect, bar.area) {
        let _ = unsafe { DestroyWindow(window) };
        crate::log(
            "recording: the microphone's notice NOT shown: Windows would not keep it out of screen copies, and it would lie over the area",
        );
        bar.pressed_away = true;
        return;
    }
    unsafe { show_picture(window, at, &canvas) };
    let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    bar.notice = Some((window, rect));
    crate::log("recording: the microphone is gone, and the notice at the bottom right says so");
    publish(bar);
}

/// Hands a picture to Windows as a window's own, at a place on the desktop.
unsafe fn show_picture(hwnd: HWND, at: (i32, i32), canvas: &Canvas) {
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let _ = unsafe {
        UpdateLayeredWindow(
            hwnd,
            None,
            Some(&POINT { x: at.0, y: at.1 }),
            Some(&SIZE {
                cx: canvas.width,
                cy: canvas.height,
            }),
            Some(canvas.dc),
            Some(&POINT { x: 0, y: 0 }),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )
    };
}

/// One look at the recording: what it shows now, and the bar drawn again if that changed.
/// With no recording left, the windows go.
fn tick(hwnd: HWND) {
    let Some(shown) = session::shown() else {
        let _ = unsafe { DestroyWindow(hwnd) };
        return;
    };
    let paused = BAR.with(|cell| {
        let mut borrowed = cell.try_borrow_mut().ok()?;
        let bar = borrowed.as_mut()?;
        for (level, sound) in bar
            .levels
            .iter_mut()
            .zip([shown.microphone, shown.computer])
        {
            *level = sound.level.max(*level * LEVEL_FALL);
        }
        let changed = (bar.shown.paused != shown.paused).then_some(shown.paused);
        // A question that came or went moves every control from under the pointer.
        if bar.shown.asking != shown.asking {
            bar.hot = None;
            bar.pressed = None;
        }
        bar.shown = shown;
        notice(bar);
        changed
    });
    // The tray's item says what a press of it does now.
    if let Some(paused) = paused {
        session::tray_paused(paused);
    }
    redraw();
}

/// A control was pressed and let go on.
fn press(hwnd: HWND, control: Control) {
    match control {
        Control::Pause => session::toggle_pause(),
        // On threads of their own: the file's closing is waited for, and this one draws.
        Control::Stop => {
            std::thread::spawn(session::stop);
        }
        Control::Yes => {
            std::thread::spawn(|| session::answer_throw_away(true));
        }
        Control::No => session::answer_throw_away(false),
        Control::Throw => session::ask_to_throw_away(),
        Control::Microphone => session::switch_sound(Source::Microphone),
        Control::Computer => session::switch_sound(Source::Computer),
    }
    tick(hwnd);
}

unsafe extern "system" fn outline_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// The notice: a press on it puts it away until the microphone goes again.
unsafe extern "system" fn notice_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONUP => {
            BAR.with(|cell| {
                if let Ok(mut borrowed) = cell.try_borrow_mut() {
                    if let Some(bar) = borrowed.as_mut() {
                        bar.pressed_away = true;
                        notice(bar);
                    }
                }
            });
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn bar_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    /// WM_MOUSELEAVE, which the windows crate keeps with the controls.
    const WM_MOUSELEAVE: u32 = 0x02A3;
    let point = || {
        (
            (lparam.0 & 0xFFFF) as i16 as i32,
            ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
        )
    };
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_TIMER if wparam.0 == TICK => {
            tick(hwnd);
            LRESULT(0)
        }
        WM_OVER => {
            let _ = unsafe { DestroyWindow(hwnd) };
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = unsafe { KillTimer(Some(hwnd), TICK) };
            let others = BAR.with(|cell| {
                cell.try_borrow_mut().ok().and_then(|mut bar| {
                    bar.as_mut().map(|bar| {
                        let mut others = std::mem::take(&mut bar.outline);
                        others.extend(bar.notice.take().map(|(window, _)| window));
                        others
                    })
                })
            });
            for window in others.unwrap_or_default() {
                let _ = unsafe { DestroyWindow(window) };
            }
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE => {
            let (x, y) = point();
            // Dragged: the bar goes where the pointer takes the point it holds, and stays
            // whole on the display its middle is on.
            let moved = BAR.with(|cell| {
                let mut borrowed = cell.try_borrow_mut().ok()?;
                let bar = borrowed.as_mut()?;
                let held = bar.held.filter(|_| msg == WM_MOUSEMOVE)?;
                let (width, height) = (bar.layout.width, bar.layout.height);
                let mut left = bar.centre - width / 2 + x - held.0;
                let mut top = bar.top + y - held.1;
                if let Some((display, _)) = display_at(left + width / 2, top + height / 2) {
                    left = left
                        .min(display.x + display.width as i32 - width)
                        .max(display.x);
                    top = top
                        .min(display.y + display.height as i32 - height)
                        .max(display.y);
                }
                bar.centre = left + width / 2;
                bar.top = top;
                publish(bar);
                Some((left, top))
            });
            if let Some((left, top)) = moved {
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        left,
                        top,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
                return LRESULT(0);
            }
            let changed = BAR.with(|cell| {
                let mut borrowed = cell.try_borrow_mut().ok()?;
                let bar = borrowed.as_mut()?;
                let hot = if msg == WM_MOUSELEAVE {
                    bar.tracking = false;
                    None
                } else {
                    if !bar.tracking {
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        bar.tracking = unsafe { TrackMouseEvent(&mut track) }.is_ok();
                    }
                    control_at(&bar.layout, bar.shown.ending, x, y)
                };
                let changed = hot != bar.hot;
                bar.hot = hot;
                Some(changed)
            });
            if changed == Some(true) {
                redraw();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (x, y) = point();
            BAR.with(|cell| {
                if let Ok(mut borrowed) = cell.try_borrow_mut() {
                    if let Some(bar) = borrowed.as_mut() {
                        bar.pressed = control_at(&bar.layout, bar.shown.ending, x, y);
                        // A press on the bar itself takes hold of it, to drag it aside.
                        bar.held = bar.pressed.is_none().then_some((x, y));
                    }
                }
            });
            unsafe { SetCapture(hwnd) };
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let _ = unsafe { ReleaseCapture() };
            let (x, y) = point();
            let chosen = BAR.with(|cell| {
                let mut borrowed = cell.try_borrow_mut().ok()?;
                let bar = borrowed.as_mut()?;
                bar.held = None;
                let pressed = bar.pressed.take()?;
                (control_at(&bar.layout, bar.shown.ending, x, y) == Some(pressed))
                    .then_some(pressed)
            });
            if let Some(control) = chosen {
                press(hwnd, control);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// The bar as pictures to look at, since Windows keeps it out of every copy of the screen:
/// recording, with a sound heard; paused; the microphone switched off; the microphone not
/// to be had, with its word; the scaled word; the file being closed; Pause under the
/// pointer; the question; the question with Keep under the pointer; and, last, the notice
/// that the microphone is gone. One under the other, over a light ground and a dark one.
/// RGBA, with its width and height.
pub fn looks(scale: u32) -> Option<(Vec<u8>, u32, u32)> {
    let face = crate::magnifier::font(scale);
    let area = DesktopRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    let sound = |on: bool, missing: bool, level: f32| Sound { on, missing, level };
    let base = Shown {
        rect: area,
        seconds: 83,
        paused: false,
        ending: false,
        asking: false,
        word: None,
        microphone: sound(true, false, 0.4),
        computer: sound(true, false, 0.05),
    };
    let states: Vec<(Shown, Option<Control>)> = vec![
        (base.clone(), None),
        (
            Shown {
                paused: true,
                seconds: 4283,
                ..base.clone()
            },
            None,
        ),
        (
            Shown {
                microphone: sound(false, false, 0.0),
                ..base.clone()
            },
            None,
        ),
        (
            Shown {
                microphone: sound(true, true, 0.0),
                word: Some("The microphone: No device".to_string()),
                ..base.clone()
            },
            None,
        ),
        (
            Shown {
                word: Some("Recorded at 3840x1080".to_string()),
                ..base.clone()
            },
            None,
        ),
        (
            Shown {
                ending: true,
                ..base.clone()
            },
            None,
        ),
        (base.clone(), Some(Control::Pause)),
        (
            Shown {
                asking: true,
                paused: true,
                ..base.clone()
            },
            None,
        ),
        (
            Shown {
                asking: true,
                paused: true,
                ..base.clone()
            },
            Some(Control::No),
        ),
    ];
    let mut pictures = Vec::new();
    for (shown, hot) in &states {
        let layout = layout(face, scale, shown);
        let levels = [shown.microphone.level, shown.computer.level];
        pictures.push(picture(
            &layout,
            face,
            scale,
            &drawn(shown, levels, *hot, scale),
        )?);
    }
    pictures.push(notice_picture(face, scale)?);
    if !face.is_invalid() {
        let _ = unsafe { DeleteObject(HGDIOBJ(face.0)) };
    }
    let pad = scaled(16, scale);
    let column = pictures.iter().map(|p| p.width).max()? + 2 * pad;
    let width = column * 2;
    let height = pictures.iter().map(|p| p.height + pad).sum::<i32>() + pad;
    let mut rgba = vec![255u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let ground = if x < column {
                [236, 238, 240]
            } else {
                [24, 26, 30]
            };
            let at = ((y * width + x) * 4) as usize;
            rgba[at..at + 3].copy_from_slice(&ground);
        }
    }
    let mut top = pad;
    for picture in pictures.iter_mut() {
        let (w, h) = (picture.width, picture.height);
        let pixels = picture.pixels().to_vec();
        for side in 0..2 {
            for y in 0..h {
                for x in 0..w {
                    let from = ((y * w + x) * 4) as usize;
                    let to = (((top + y) * width + side * column + pad + x) * 4) as usize;
                    let alpha = pixels[from + 3] as u32;
                    for (channel, source) in [(0, 2), (1, 1), (2, 0)] {
                        let under = rgba[to + channel] as u32;
                        rgba[to + channel] = (pixels[from + source] as u32
                            + under * (255 - alpha) / 255)
                            .min(255) as u8;
                    }
                }
            }
        }
        top += h + pad;
    }
    Some((rgba, width as u32, height as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, width: u32, height: u32) -> DesktopRect {
        DesktopRect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn the_time_is_minutes_and_seconds_and_hours_once_there_is_one() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(7), "0:07");
        assert_eq!(clock(83), "1:23");
        assert_eq!(clock(3599), "59:59");
        assert_eq!(clock(3600), "1:00:00");
        assert_eq!(clock(4283), "1:11:23");
    }

    #[test]
    fn the_outline_lies_outside_the_area_where_the_display_has_room() {
        let display = rect(0, 0, 1920, 1080);
        let area = rect(100, 200, 640, 360);
        let [top, bottom, left, right] = outline(area, display, 2);
        assert_eq!(top, (rect(98, 198, 644, 2), false));
        assert_eq!(bottom, (rect(98, 560, 644, 2), false));
        assert_eq!(left, (rect(98, 200, 2, 360), false));
        assert_eq!(right, (rect(740, 200, 2, 360), false));
    }

    #[test]
    fn a_side_with_no_room_outside_lies_on_the_areas_own_edge() {
        let display = rect(0, 0, 1920, 1080);
        // The whole display: every side inside, none past the display's edge.
        for (side, inside) in outline(display, display, 2) {
            assert!(inside);
            assert!(side.x >= 0 && side.y >= 0);
            assert!(side.x + side.width as i32 <= 1920 && side.y + side.height as i32 <= 1080);
        }
        // Against the left and the bottom only.
        let [top, bottom, left, right] = outline(rect(0, 720, 640, 360), display, 2);
        assert_eq!(top, (rect(0, 718, 642, 2), false));
        assert_eq!(bottom, (rect(0, 1078, 642, 2), true));
        assert_eq!(left, (rect(0, 720, 2, 360), true));
        assert_eq!(right, (rect(640, 720, 2, 360), false));
    }

    #[test]
    fn the_bar_sits_in_the_bottom_middle_above_the_taskbar_whatever_the_area_is() {
        let work = rect(0, 0, 1920, 1032);
        let size = (320, 56);
        let over = rect(600, 800, 800, 232);
        let clear = rect(0, 0, 400, 300);
        assert_eq!(place(work, clear, size, true, 24), (960, 952));
        assert_eq!(place(work, over, size, true, 24), (960, 952));
        assert_eq!(place(work, clear, size, false, 24), (960, 952));
    }

    #[test]
    fn a_bar_windows_will_not_keep_out_goes_to_the_top_when_it_would_lie_over_the_area() {
        let work = rect(0, 0, 1920, 1032);
        let size = (320, 56);
        assert_eq!(
            place(work, rect(600, 800, 800, 232), size, false, 24),
            (960, 24)
        );
        // With the area under both places it stays where it belongs.
        assert_eq!(
            place(work, rect(0, 0, 1920, 1032), size, false, 24),
            (960, 952)
        );
    }

    #[test]
    fn the_controls_are_laid_left_to_right_and_found_under_a_point() {
        let layout = lay_out(100, false, 30, 40, 70, 34);
        let order: Vec<Control> = layout.controls.iter().map(|c| c.0).collect();
        assert_eq!(
            order,
            [
                Control::Pause,
                Control::Stop,
                Control::Microphone,
                Control::Computer,
                Control::Throw
            ]
        );
        assert_eq!(layout.height, 56);
        // The time's place is never narrower than the narrowest, so 40 here.
        assert_eq!(layout.controls[0].1, (24 + 40 + 12, 8, 40, 40));
        let mut right = 0;
        for (control, (x, y, w, h)) in layout.controls.iter().copied() {
            assert!(x >= right, "{control:?} overlaps the one before it");
            right = x + w;
            assert_eq!(
                control_at(&layout, false, x + w / 2, y + h / 2),
                Some(control)
            );
            assert_eq!(control_at(&layout, true, x + w / 2, y + h / 2), None);
        }
        assert_eq!(layout.width, right + 8);
        assert_eq!(
            control_at(&layout, false, 30, 28),
            None,
            "the text is no control"
        );
    }

    #[test]
    fn the_question_has_its_two_answers_and_keep_is_the_last() {
        let layout = lay_out(100, true, 180, 40, 70, 34);
        let order: Vec<Control> = layout.controls.iter().map(|c| c.0).collect();
        assert_eq!(order, [Control::Yes, Control::No]);
        let (_, (x, _, w, _)) = layout.controls[1];
        assert_eq!(layout.width, x + w + 8);
        assert_eq!(layout.controls[0].1, (24 + 180 + 12, 8, 70 + 36, 40));
    }

    #[test]
    fn the_notice_sits_in_the_bottom_right_as_far_in_as_the_bar_is_up() {
        let work = rect(0, 0, 1920, 1032);
        let size = notice_size(100, 150);
        assert_eq!(size, (16 + 20 + 10 + 150 + 24, 56));
        assert_eq!(
            notice_place(work, size, 24),
            (1920 - 24 - size.0, 1032 - 24 - 56)
        );
    }

    #[test]
    fn the_level_is_empty_at_its_floor_and_full_at_the_loudest() {
        assert_eq!(level_fraction(0.0), 0.0);
        assert_eq!(level_fraction(1.0), 1.0);
        assert!(level_fraction(0.001) < 0.01);
        let half = level_fraction(10f32.powf(-24.0 / 20.0));
        assert!(
            (half - 0.5).abs() < 0.01,
            "24 decibels under full is half: {half}"
        );
    }
}
