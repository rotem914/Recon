//! Click rings (the recording plan's S5.14 and C21; Rotem, 2027-01-01): while a recording
//! runs, a left press inside the recorded area gets a ring where it landed. The ring is a
//! small window of its own on the screen, so Rotem sees it as he clicks and the recording
//! shows exactly that: nothing is drawn into the recording's pictures.
//!
//! The look is his: Recon's blue, a ring that comes in with a small jump (the easing known
//! as back out), and a copy of it that grows outward and fades, an echo. The sizes and the
//! times are provisional.
//!
//! Windows tells this thread of every mouse press while the recording runs, and of nothing
//! once it has ended. A press on the recording's own bar gets no ring, and neither does one
//! outside the area or while the recording is paused. The window takes no press and no
//! focus, so the click goes where it was aimed.
//!
//! Every move of the mouse passes through what Windows calls here, so that call does next
//! to nothing: it looks at the kind of event and, for a left press, leaves this thread a
//! note of where. The ring is made after the call has returned. Nothing in it waits on a
//! lock, and nothing in it can end Recon.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClassNameW, GetMessageW, KillTimer, PeekMessageW, PostQuitMessage, PostThreadMessageW,
    RegisterClassExW, SetTimer, SetWindowsHookExW, ShowWindow, UnhookWindowsHookEx,
    UpdateLayeredWindow, WindowFromPoint, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, SW_SHOWNOACTIVATE,
    ULW_ALPHA, WH_MOUSE_LL, WM_APP, WM_LBUTTONDOWN, WM_QUIT, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use super::engine::{engine, State as Recorder};
use crate::capture::coords::DesktopRect;
use crate::scrolling::draw::Canvas;

/// Recon's blue, the trim frame's and Save's.
pub const BLUE: (u8, u8, u8) = (0x2D, 0x41, 0xD7);
/// The ring at rest, in pixels at a scale of 100%: its radius and its line.
pub const RADIUS_PX: f64 = 16.0;
pub const LINE_PX: f64 = 3.0;
/// The echo: how far it grows, of the ring's radius, and its thinner line.
pub const ECHO_REACH: f64 = 1.9;
pub const ECHO_LINE_PX: f64 = 2.0;
/// The times, in milliseconds: the jump in, how long the ring then stands whole, and the
/// end of it all; the echo leaves a moment after the press.
pub const IN_MS: f64 = 180.0;
pub const WHOLE_UNTIL_MS: f64 = 260.0;
pub const LIFE_MS: f64 = 480.0;
pub const ECHO_FROM_MS: f64 = 60.0;
/// The ring begins at this share of its size.
const START: f64 = 0.3;
/// How many rings stand at once, for a burst of presses.
const AT_ONCE: usize = 8;
const CLASS: PCWSTR = w!("ReconClickRing");
const PLANTED: u32 = WM_APP + 41;

/// The easing known as back out: it runs past 1 and settles on it.
pub fn back_out(x: f64) -> f64 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    let x = x.clamp(0.0, 1.0) - 1.0;
    1.0 + c3 * x.powi(3) + c1 * x.powi(2)
}

/// A ring at one moment: the ring's radius and how solid it is, and the echo's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub ring: (f64, f64),
    pub echo: Option<(f64, f64)>,
}

/// How a ring looks so many milliseconds after its press, at a scale where 1 is 100%. None
/// once it is over.
pub fn look(ms: f64, scale: f64) -> Option<Look> {
    if !(0.0..LIFE_MS).contains(&ms) {
        return None;
    }
    let radius = RADIUS_PX * scale;
    let ring = (
        radius * (START + (1.0 - START) * back_out(ms / IN_MS)),
        if ms <= WHOLE_UNTIL_MS {
            1.0
        } else {
            1.0 - (ms - WHOLE_UNTIL_MS) / (LIFE_MS - WHOLE_UNTIL_MS)
        },
    );
    let echo = (ms >= ECHO_FROM_MS).then(|| {
        let along = (ms - ECHO_FROM_MS) / (LIFE_MS - ECHO_FROM_MS);
        let eased = 1.0 - (1.0 - along).powi(3);
        (
            radius * (1.0 + (ECHO_REACH - 1.0) * eased),
            0.6 * (1.0 - along),
        )
    });
    Some(Look { ring, echo })
}

/// The side of the square a ring is drawn in, in pixels: room for the echo at its largest.
pub fn side(scale: f64) -> i32 {
    2 * (RADIUS_PX * ECHO_REACH * scale + ECHO_LINE_PX * scale + 2.0).ceil() as i32
}

/// Draws a ring into a square of pixels, blue, green, red and how solid, the colours
/// already multiplied by how solid, as Windows wants a window's picture. Everything else in
/// the square is see-through.
pub fn paint(pixels: &mut [u8], side: i32, look: &Look, scale: f64) {
    let middle = (side as f64 - 1.0) / 2.0;
    let part = |distance: f64, (radius, solid): (f64, f64), line: f64| {
        ((line * scale) / 2.0 + 0.5 - (distance - radius).abs()).clamp(0.0, 1.0) * solid
    };
    for y in 0..side {
        for x in 0..side {
            let distance = ((x as f64 - middle).powi(2) + (y as f64 - middle).powi(2)).sqrt();
            let ring = part(distance, look.ring, LINE_PX);
            let echo = look
                .echo
                .map_or(0.0, |echo| part(distance, echo, ECHO_LINE_PX));
            let solid = 1.0 - (1.0 - ring) * (1.0 - echo);
            let at = ((y * side + x) * 4) as usize;
            for (offset, colour) in [(0, BLUE.2), (1, BLUE.1), (2, BLUE.0)] {
                pixels[at + offset] = (colour as f64 * solid).round() as u8;
            }
            pixels[at + 3] = (255.0 * solid).round() as u8;
        }
    }
}

/// Whether a recording has its rings on, which opening that is, and the thread that shows
/// them. A thread shows rings only for the opening it was started for, so one left over
/// from a recording that ended a moment ago never shows a ring in the next.
static OPEN: AtomicBool = AtomicBool::new(false);
static OPENING: AtomicU32 = AtomicU32::new(0);
static THREAD: AtomicU32 = AtomicU32::new(0);
/// The rings standing now, for whoever checks them: each window and its square on the
/// desktop.
static LIVE: Mutex<Vec<(isize, i32, i32, i32)>> = Mutex::new(Vec::new());
/// How many were shown since the rings were last opened.
static SHOWN: AtomicU32 = AtomicU32::new(0);

struct Ring {
    window: HWND,
    at: (i32, i32),
    born: Instant,
    canvas: Canvas,
}

struct State {
    area: DesktopRect,
    scale: f64,
    rings: Vec<Ring>,
    timer: usize,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// The opening this thread was started for.
    static MINE: Cell<u32> = const { Cell::new(0) };
}

/// Whether the rings are on, and for the opening this thread belongs to.
fn mine() -> bool {
    OPEN.load(Ordering::SeqCst) && OPENING.load(Ordering::SeqCst) == MINE.with(Cell::get)
}

/// The rings are on for a recording of this area. Asked twice, the first stands.
pub fn open(area: DesktopRect) {
    if OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    SHOWN.store(0, Ordering::SeqCst);
    let opening = OPENING.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    let started = std::thread::Builder::new()
        .name("recon-click-rings".to_string())
        .spawn(move || unsafe { run(area, opening) });
    if started.is_err() {
        OPEN.store(false, Ordering::SeqCst);
        crate::log("recording: no thread for the click rings; the recording has none");
    }
}

/// The recording is over: Windows no longer tells Recon of presses, and the rings go.
pub fn close() {
    if !OPEN.swap(false, Ordering::SeqCst) {
        return;
    }
    let thread = THREAD.swap(0, Ordering::SeqCst);
    if thread != 0 {
        let _ = unsafe { PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
    }
    crate::log(&format!(
        "recording: {} click rings were shown",
        SHOWN.load(Ordering::SeqCst)
    ));
}

/// The rings standing now: each one's window and its square on the desktop.
pub fn live() -> Vec<(isize, i32, i32, i32)> {
    LIVE.lock().map(|live| live.clone()).unwrap_or_default()
}

/// For the checks: a press at that place of the desktop, as Windows would tell of one.
#[cfg(feature = "stage0-checks")]
pub fn plant(x: i32, y: i32) -> bool {
    let thread = THREAD.load(Ordering::SeqCst);
    thread != 0
        && unsafe {
            PostThreadMessageW(
                thread,
                PLANTED,
                WPARAM(x as u32 as usize),
                LPARAM(y as isize),
            )
        }
        .is_ok()
}

unsafe extern "system" fn ring_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

/// What Windows calls at every move and press of the mouse while the rings are on. It
/// looks at left presses alone, leaves this thread a note of where one landed, and hands
/// everything on at once: the ring is made when this call has returned.
unsafe extern "system" fn heard(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if !mine() {
        // The recording is over and the word to end did not arrive: end here, so that no
        // ring is shown after it and Windows is no longer told of the mouse.
        unsafe { PostQuitMessage(0) };
    } else if code >= 0 && wparam.0 as u32 == WM_LBUTTONDOWN && lparam.0 != 0 {
        let told = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        let _ = unsafe {
            PostThreadMessageW(
                GetCurrentThreadId(),
                PLANTED,
                WPARAM(told.pt.x as u32 as usize),
                LPARAM(told.pt.y as isize),
            )
        };
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Whether a place of the desktop is on one of the recording's own windows: its bar, its
/// outline, its notice.
fn on_the_bar(x: i32, y: i32) -> bool {
    let window = unsafe { WindowFromPoint(POINT { x, y }) };
    if window.is_invalid() {
        return false;
    }
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..length]).starts_with("ReconRecording")
}

/// A left press at a place of the desktop: a ring, where one belongs.
fn press(x: i32, y: i32) {
    if !mine() {
        return;
    }
    STATE.with(|cell| {
        // Held by nobody else on this thread; were it ever, the press is let go, not waited for.
        let Ok(mut state) = cell.try_borrow_mut() else {
            return;
        };
        let Some(state) = state.as_mut() else { return };
        let area = state.area;
        let inside = x >= area.x
            && y >= area.y
            && x < area.x + area.width as i32
            && y < area.y + area.height as i32;
        if !inside || on_the_bar(x, y) {
            return;
        }
        // Read as one number, with no lock taken: paused, or being closed.
        if matches!(engine().state(), Recorder::Paused | Recorder::Ending) {
            return;
        }
        let side = side(state.scale);
        let at = (x - side / 2, y - side / 2);
        let Some(mut canvas) = Canvas::new(side, side) else {
            return;
        };
        let Some(first) = look(0.0, state.scale) else {
            return;
        };
        paint(canvas.pixels(), side, &first, state.scale);
        let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
        let window = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT,
                CLASS,
                PCWSTR::null(),
                WS_POPUP,
                at.0,
                at.1,
                side,
                side,
                None,
                None,
                Some(instance.into()),
                None,
            )
        };
        let Ok(window) = window else { return };
        unsafe { show(window, at, &canvas) };
        let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
        if state.rings.len() >= AT_ONCE {
            let oldest = state.rings.remove(0);
            let _ = unsafe { DestroyWindow(oldest.window) };
        }
        state.rings.push(Ring {
            window,
            at,
            born: Instant::now(),
            canvas,
        });
        SHOWN.fetch_add(1, Ordering::SeqCst);
        if state.timer == 0 {
            state.timer = unsafe { SetTimer(None, 0, 15, None) };
        }
        publish(state);
    });
}

fn publish(state: &State) {
    if let Ok(mut live) = LIVE.lock() {
        *live = state
            .rings
            .iter()
            .map(|ring| {
                (
                    ring.window.0 as isize,
                    ring.at.0,
                    ring.at.1,
                    ring.canvas.width,
                )
            })
            .collect();
    }
}

/// Hands a ring's picture to Windows as its window's own.
unsafe fn show(window: HWND, at: (i32, i32), canvas: &Canvas) {
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };
    let _ = unsafe {
        UpdateLayeredWindow(
            window,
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

/// Every ring drawn as it is now, and the ones that are over taken away.
fn tick() {
    STATE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return;
        };
        let Some(state) = state.as_mut() else { return };
        let scale = state.scale;
        state.rings.retain_mut(|ring| {
            let ms = ring.born.elapsed().as_secs_f64() * 1000.0;
            match look(ms, scale) {
                Some(now) => {
                    let side = ring.canvas.width;
                    paint(ring.canvas.pixels(), side, &now, scale);
                    unsafe { show(ring.window, ring.at, &ring.canvas) };
                    true
                }
                None => {
                    let _ = unsafe { DestroyWindow(ring.window) };
                    false
                }
            }
        });
        if state.rings.is_empty() && state.timer != 0 {
            let _ = unsafe { KillTimer(None, state.timer) };
            state.timer = 0;
        }
        publish(state);
    });
}

unsafe fn run(area: DesktopRect, opening: u32) {
    MINE.with(|mine| mine.set(opening));
    let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    let class = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(ring_proc),
        hInstance: instance.into(),
        hbrBackground: HBRUSH::default(),
        lpszClassName: CLASS,
        ..Default::default()
    };
    // Registering twice is harmless: the first one stands.
    unsafe { RegisterClassExW(&class) };
    let scale = super::bar::work_area(area).map_or(100, |(_, scale)| scale) as f64 / 100.0;
    STATE.with(|cell| {
        *cell.borrow_mut() = Some(State {
            area,
            scale,
            rings: Vec::new(),
            timer: 0,
        });
    });
    // The thread has a queue of messages before anyone is given its number.
    let mut message = MSG::default();
    let _ = unsafe { PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE) };
    if mine() {
        THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
    }
    let hook = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(heard), Some(instance.into()), 0) };
    match &hook {
        Ok(_) => {
            crate::log("recording: click rings are on, a ring at every left press inside the area")
        }
        Err(err) => crate::log(&format!(
            "recording: Windows would not tell of mouse presses, so no click rings: {err}"
        )),
    }
    while mine() && unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        match message.message {
            WM_TIMER if message.hwnd.is_invalid() => tick(),
            PLANTED => press(message.wParam.0 as u32 as i32, message.lParam.0 as i32),
            _ => {
                unsafe { DispatchMessageW(&message) };
            }
        }
    }
    if let Ok(hook) = hook {
        let _ = unsafe { UnhookWindowsHookEx(hook) };
    }
    STATE.with(|cell| {
        if let Some(state) = cell.borrow_mut().take() {
            if state.timer != 0 {
                let _ = unsafe { KillTimer(None, state.timer) };
            }
            for ring in state.rings {
                let _ = unsafe { DestroyWindow(ring.window) };
            }
        }
    });
    // The list of rings standing is emptied, unless a newer opening already writes it.
    if OPENING.load(Ordering::SeqCst) == opening {
        if let Ok(mut live) = LIVE.lock() {
            live.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_jumps_in_past_its_size_and_settles_on_it() {
        assert!((back_out(0.0)).abs() < 1e-9);
        assert!((back_out(1.0) - 1.0).abs() < 1e-9);
        let most = (0..=100)
            .map(|i| back_out(i as f64 / 100.0))
            .fold(0.0, f64::max);
        assert!(
            most > 1.05 && most < 1.15,
            "it runs past 1 by a little: {most}"
        );
        let first = look(0.0, 1.0).expect("a ring at its press");
        assert!((first.ring.0 - RADIUS_PX * START).abs() < 1e-9 && first.ring.1 == 1.0);
        assert!(first.echo.is_none());
        let largest = (0..IN_MS as i32)
            .filter_map(|ms| look(ms as f64, 1.0))
            .map(|look| look.ring.0)
            .fold(0.0, f64::max);
        assert!(
            largest > RADIUS_PX,
            "on its way in it is larger than at rest"
        );
        let rest = look(IN_MS, 1.0).expect("a ring");
        assert!((rest.ring.0 - RADIUS_PX).abs() < 1e-9 && rest.ring.1 == 1.0);
    }

    #[test]
    fn the_echo_grows_outward_and_fades_and_then_it_is_all_over() {
        let mut before = (0.0, 1.0);
        for ms in (ECHO_FROM_MS as i32..LIFE_MS as i32).step_by(10) {
            let echo = look(ms as f64, 1.0).and_then(|l| l.echo).expect("an echo");
            assert!(
                echo.0 >= before.0 && echo.1 <= before.1,
                "at {ms} ms: {echo:?}"
            );
            before = echo;
        }
        assert!(before.0 > RADIUS_PX * 1.8 && before.0 <= RADIUS_PX * ECHO_REACH);
        assert!(before.1 < 0.05);
        let late = look(LIFE_MS - 1.0, 1.0).expect("a ring");
        assert!(late.ring.1 < 0.02, "the ring has faded: {late:?}");
        assert!(look(LIFE_MS, 1.0).is_none() && look(-1.0, 1.0).is_none());
        // Twice the scale, twice the size.
        let double = look(IN_MS, 2.0).expect("a ring");
        assert!((double.ring.0 - 2.0 * RADIUS_PX).abs() < 1e-9);
        assert!(side(2.0) > side(1.0) && side(1.0) as f64 > 2.0 * RADIUS_PX * ECHO_REACH);
    }

    #[test]
    fn a_ring_is_painted_blue_on_its_line_and_see_through_elsewhere() {
        let side = side(1.0);
        let mut pixels = vec![9u8; (side * side * 4) as usize];
        let rest = look(IN_MS, 1.0).expect("a ring");
        let only_ring = Look {
            ring: rest.ring,
            echo: None,
        };
        paint(&mut pixels, side, &only_ring, 1.0);
        let at = |pixels: &[u8], x: i32, y: i32| {
            let i = ((y * side + x) * 4) as usize;
            (pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3])
        };
        let middle = side / 2;
        assert_eq!(
            at(&pixels, middle, middle),
            (0, 0, 0, 0),
            "the middle is see-through"
        );
        assert_eq!(at(&pixels, 0, 0), (0, 0, 0, 0), "and so is a corner");
        let on_line = at(&pixels, middle + RADIUS_PX as i32, middle);
        assert_eq!(
            on_line,
            (BLUE.2, BLUE.1, BLUE.0, 255),
            "the line is Recon's blue"
        );
        // Half as solid, every colour is half: the colours are multiplied.
        let half = Look {
            ring: (rest.ring.0, 0.5),
            echo: None,
        };
        paint(&mut pixels, side, &half, 1.0);
        let faded = at(&pixels, middle + RADIUS_PX as i32, middle);
        assert_eq!(faded.3, 128);
        assert!((faded.0 as i32 - BLUE.2 as i32 / 2).abs() <= 1);
    }
}
