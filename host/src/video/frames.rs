//! The screen's own pictures, as Windows hands them to a recorder (the plan's 3.2).
//!
//! One display is captured through Windows.Graphics.Capture. Every frame's chosen area is
//! copied into a texture of the recorder's own and the frame is let go at once: anything
//! slower starves Windows' pool of frames, and Windows then skips them. Which frame a file
//! gets, and when, is the pacer's business (3.4) and not this module's: here the newest copy
//! simply replaces the one before.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use windows::core::{w, IInspectable, Interface};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureAccess,
    GraphicsCaptureAccessKind, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11DeviceContext, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromRect, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONULL,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_PIN};
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;

use super::media::Media;
use super::path::{Card, Step};
use crate::capture::coords::{desktop_to_image, DesktopRect, FrameGeometry, ImageRect};

/// How many steps Windows' clock makes in a second.
pub fn frequency() -> i64 {
    static FREQUENCY: OnceLock<i64> = OnceLock::new();
    *FREQUENCY.get_or_init(|| {
        let mut steps = 0;
        // It cannot fail on any Windows this runs on; a zero would only divide by zero below.
        let _ = unsafe { QueryPerformanceFrequency(&mut steps) };
        steps.max(1)
    })
}

/// Windows' clock now, in ten-millionths of a second: the unit a frame's own time is in.
pub fn now() -> i64 {
    let mut steps = 0;
    let _ = unsafe { QueryPerformanceCounter(&mut steps) };
    (i128::from(steps) * 10_000_000 / i128::from(frequency())) as i64
}

/// An area of one display: which display, where that display lies on the desktop, and the area
/// in the display's own pixels.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub display: HMONITOR,
    pub display_rect: DesktopRect,
    pub inside: ImageRect,
}

impl Area {
    /// The display a desktop rectangle lies on and the rectangle in that display's pixels,
    /// through the one conversion (`capture/coords.rs`). A rectangle that leaves its display
    /// is refused: an area stays inside one display (the plan's Part 1).
    pub fn of(rect: DesktopRect) -> Result<Area, String> {
        let wanted = RECT {
            left: rect.x,
            top: rect.y,
            right: rect.x.saturating_add_unsigned(rect.width),
            bottom: rect.y.saturating_add_unsigned(rect.height),
        };
        let display = unsafe { MonitorFromRect(&wanted, MONITOR_DEFAULTTONULL) };
        if display.0.is_null() {
            return Err("the area is on no display".to_string());
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(display, &mut info) }.as_bool() {
            return Err("the area's display could not be read".to_string());
        }
        let whole = info.rcMonitor;
        let display_rect = DesktopRect {
            x: whole.left,
            y: whole.top,
            width: (whole.right - whole.left).max(0) as u32,
            height: (whole.bottom - whole.top).max(0) as u32,
        };
        let inside = desktop_to_image(
            FrameGeometry {
                origin_x: display_rect.x,
                origin_y: display_rect.y,
                width: display_rect.width,
                height: display_rect.height,
            },
            rect,
        )
        .map_err(|why| format!("the area does not lie inside one display: {why:?}"))?;
        Ok(Area {
            display,
            display_rect,
            inside,
        })
    }
}

/// What is asked about the line Windows draws around a display being captured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Border {
    /// Left as Windows has it: drawn.
    Left,
    /// Switched off, with nothing asked first.
    Off,
    /// Windows asked for leave to capture with no border, then switched off.
    AskedOff,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub pointer: bool,
    pub border: Border,
}

/// What Windows said to the border's request and to its switch.
#[derive(Clone, Debug, Default)]
pub struct BorderSaid {
    pub asked: Option<String>,
    pub switched: Option<String>,
    /// What the session says afterwards; `None` on a Windows too old to have the switch.
    pub required: Option<bool>,
}

/// One frame, as it arrived.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    /// Windows' clock when the handler was called.
    pub at: i64,
    /// The frame's own time, as Windows stamped it.
    pub stamp: i64,
    pub width: i32,
    pub height: i32,
    /// Whether the area lay inside it and was copied.
    pub copied: bool,
}

/// What the handler and the recorder both hold.
struct Shared {
    context: ID3D11DeviceContext,
    latest: ID3D11Texture2D,
    area: ImageRect,
    /// The gate's instrument: every arrival. The product keeps the newest picture and no list.
    log: Mutex<Vec<Arrival>>,
    /// Whether the list is kept. A recording runs for hours and keeps none (`Frames::quiet`).
    listed: AtomicBool,
    /// How many frames have come, listed or not.
    come: AtomicUsize,
    /// The latest moment a frame has said it is of, and how many came saying a moment no
    /// later than one before them: counted only, for the checks.
    stamped: AtomicI64,
    back: AtomicU32,
    /// Set from outside when the recording is over: nothing more is taken from the screen,
    /// whatever else is still being closed (the plan's 3.6, "one way down").
    over: Arc<AtomicBool>,
    /// Frames let go unseen, for a check that needs a display that delivers none.
    withheld: AtomicBool,
    /// Windows closed what was being captured.
    closed: Arc<AtomicBool>,
    /// A frame came that no longer holds the area: the display changed under the capture.
    misfit: AtomicBool,
}

// Windows calls the handler on a thread of its own. The card is shared between threads on
// purpose: `Card` switches its protection on when it is opened.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Shared {
    /// The three things a handler may do: take the frame, copy the area, let the frame go.
    fn take(&self, frame: &Direct3D11CaptureFrame, at: i64) -> windows::core::Result<()> {
        if self.over.load(Ordering::SeqCst) || self.withheld.load(Ordering::SeqCst) {
            return frame.Close();
        }
        let stamp = frame.SystemRelativeTime()?.Duration;
        if self.stamped.fetch_max(stamp, Ordering::SeqCst) >= stamp {
            self.back.fetch_add(1, Ordering::SeqCst);
        }
        let size = frame.ContentSize()?;
        let (right, bottom) = (
            self.area.x + self.area.width,
            self.area.y + self.area.height,
        );
        // A display that changed its size under the capture no longer holds the area.
        let copied = i64::from(right) <= i64::from(size.Width)
            && i64::from(bottom) <= i64::from(size.Height);
        if copied {
            unsafe {
                let texture: ID3D11Texture2D = frame
                    .Surface()?
                    .cast::<IDirect3DDxgiInterfaceAccess>()?
                    .GetInterface()?;
                self.context.CopySubresourceRegion(
                    &self.latest,
                    0,
                    0,
                    0,
                    0,
                    &texture,
                    0,
                    Some(&D3D11_BOX {
                        left: self.area.x,
                        top: self.area.y,
                        front: 0,
                        right,
                        bottom,
                        back: 1,
                    }),
                );
            }
        }
        if !copied {
            self.misfit.store(true, Ordering::SeqCst);
        }
        if self.listed.load(Ordering::SeqCst) {
            if let Ok(mut log) = self.log.lock() {
                log.push(Arrival {
                    at,
                    stamp,
                    width: size.Width,
                    height: size.Height,
                    copied,
                });
            }
        }
        self.come.fetch_add(1, Ordering::SeqCst);
        frame.Close()
    }
}

/// One display being captured, the area's newest picture kept on the card.
///
/// It borrows the `Media` its card was opened with, as everything made through one does.
pub struct Frames<'m> {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    token: i64,
    /// What is captured, and its handler for being closed.
    item: GraphicsCaptureItem,
    closing: i64,
    shared: Arc<Shared>,
    staging: ID3D11Texture2D,
    pub border: BorderSaid,
    /// Whether Windows' capture library was pinned, to stay loaded for good.
    pub pinned: bool,
    /// How long each part of getting ready took, in milliseconds, in the order it was done.
    pub ready: Vec<(&'static str, f64)>,
    /// Windows' clock at the moment the capture was started.
    pub started: i64,
    _media: PhantomData<&'m Media>,
}

impl<'m> Frames<'m> {
    pub fn start(card: &Card<'m>, area: &Area, options: Options) -> Result<Self, String> {
        let mut ready = Vec::new();
        let mut since = Instant::now();
        let mut lap = |what: &'static str| {
            ready.push((what, since.elapsed().as_secs_f64() * 1000.0));
            since = Instant::now();
        };
        unsafe {
            if !GraphicsCaptureSession::IsSupported().step("Windows asked about capture")? {
                return Err("Windows says screen capture is not to be had here".to_string());
            }
            let way_in =
                windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
                    .step("the capture's way in for a desktop program")?;
            let item: GraphicsCaptureItem = way_in
                .CreateForMonitor(area.display)
                .step("the display opened for capture")?;
            let size = item.Size().step("the display's size")?;
            // The display Windows captures has to be the one the area was measured on.
            if (size.Width as i64, size.Height as i64)
                != (
                    i64::from(area.display_rect.width),
                    i64::from(area.display_rect.height),
                )
            {
                return Err(format!(
                    "Windows captures the display as {}x{}, and the area was measured on {}x{}",
                    size.Width, size.Height, area.display_rect.width, area.display_rect.height
                ));
            }
            lap("the display opened");

            let on_card: IDXGIDevice = card.device().cast().step("the card as Windows wants it")?;
            let device: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&on_card)
                .and_then(|wrapped| wrapped.cast())
                .step("the card handed to the capture")?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
                &device,
                DirectXPixelFormat::B8G8R8A8UIntNormalized,
                2,
                size,
            )
            .step("the pool of frames")?;
            lap("the pool of frames made");

            let session = pool
                .CreateCaptureSession(&item)
                .step("the capture session")?;
            // Kept loaded for good: unloading it after a capture is a known crash (3.2).
            let mut kept = HMODULE::default();
            let pinned = GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_PIN,
                w!("graphicscapture.dll"),
                &mut kept,
            )
            .is_ok();
            session
                .SetIsCursorCaptureEnabled(options.pointer)
                .step("the pointer's switch")?;
            let mut border = BorderSaid::default();
            if options.border == Border::AskedOff {
                border.asked = Some(
                    match GraphicsCaptureAccess::RequestAccessAsync(
                        GraphicsCaptureAccessKind::Borderless,
                    )
                    .and_then(|asked| asked.get())
                    {
                        // Windows' own five answers, in its own order.
                        Ok(answer) => match answer.0 {
                            0 => "denied by the system".to_string(),
                            1 => "not declared by the app".to_string(),
                            2 => "denied by the user".to_string(),
                            3 => "the user has to be asked".to_string(),
                            4 => "allowed".to_string(),
                            other => format!("answer {other}"),
                        },
                        Err(err) => format!("refused: {err}"),
                    },
                );
            }
            if options.border != Border::Left {
                border.switched = Some(match session.SetIsBorderRequired(false) {
                    Ok(()) => "taken".to_string(),
                    Err(err) => format!("refused: {err}"),
                });
            }
            border.required = session.IsBorderRequired().ok();
            lap("the session made and set");

            let mut wanted = D3D11_TEXTURE2D_DESC {
                Width: area.inside.width,
                Height: area.inside.height,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                // As the converter wants its picture (`path.rs`).
                BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut latest = None;
            card.device()
                .CreateTexture2D(&wanted, None, Some(&mut latest))
                .step("a texture for the area")?;
            wanted.Usage = D3D11_USAGE_STAGING;
            wanted.BindFlags = 0;
            wanted.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut staging = None;
            card.device()
                .CreateTexture2D(&wanted, None, Some(&mut staging))
                .step("a texture to read the area back")?;
            let shared = Arc::new(Shared {
                context: card.context().clone(),
                latest: latest.ok_or("the card gave no texture")?,
                area: area.inside,
                log: Mutex::new(Vec::new()),
                listed: AtomicBool::new(true),
                come: AtomicUsize::new(0),
                stamped: AtomicI64::new(i64::MIN),
                back: AtomicU32::new(0),
                over: Arc::new(AtomicBool::new(false)),
                withheld: AtomicBool::new(false),
                closed: Arc::new(AtomicBool::new(false)),
                misfit: AtomicBool::new(false),
            });
            // Only a flag is set: nothing is freed inside this handler (3.2).
            let closing = {
                let closed = shared.closed.clone();
                item.Closed(
                    &TypedEventHandler::<GraphicsCaptureItem, IInspectable>::new(move |_, _| {
                        closed.store(true, Ordering::SeqCst);
                        Ok(())
                    }),
                )
                .step("the handler for the capture being closed")?
            };

            let handler = {
                let shared = shared.clone();
                TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(
                    move |pool, _| {
                        let at = now();
                        shared.take(&pool.ok()?.TryGetNextFrame()?, at)
                    },
                )
            };
            let token = pool.FrameArrived(&handler).step("the handler for frames")?;
            session.StartCapture().step("the capture started")?;
            lap("the capture started");
            Ok(Frames {
                session,
                pool,
                token,
                item,
                closing,
                shared,
                staging: staging.ok_or("the card gave no texture")?,
                border,
                pinned,
                ready,
                started: now(),
                _media: PhantomData,
            })
        }
    }

    /// Every frame that has arrived so far.
    pub fn arrivals(&self) -> Vec<Arrival> {
        self.shared
            .log
            .lock()
            .map(|log| log.clone())
            .unwrap_or_default()
    }

    /// The area's newest picture, on the card, and how many have come so far: the same count
    /// twice means that nothing new has.
    pub(super) fn newest(&self) -> (&ID3D11Texture2D, usize) {
        (&self.shared.latest, self.shared.come.load(Ordering::SeqCst))
    }

    /// Keeps no list of arrivals from here on: a recording, which may run for hours.
    pub(super) fn quiet(&self) {
        self.shared.listed.store(false, Ordering::SeqCst);
    }

    /// The flag that ends the taking: once set, from any thread, no frame is copied again.
    pub(super) fn over(&self) -> Arc<AtomicBool> {
        self.shared.over.clone()
    }

    /// Lets frames go unseen, or stops doing so. Only a check asks.
    pub(super) fn withhold(&self, withheld: bool) {
        self.shared.withheld.store(withheld, Ordering::SeqCst);
    }

    /// Whether Windows closed what was being captured. `on_purpose` says so without Windows
    /// having done it, for a check.
    pub(super) fn closed(&self, on_purpose: bool) -> bool {
        if on_purpose {
            self.shared.closed.store(true, Ordering::SeqCst);
        }
        self.shared.closed.load(Ordering::SeqCst)
    }

    /// Whether a frame came that no longer held the area.
    pub(super) fn misfit(&self) -> bool {
        self.shared.misfit.load(Ordering::SeqCst)
    }

    /// How many frames came saying a moment no later than a frame before them.
    pub(super) fn back(&self) -> u32 {
        self.shared.back.load(Ordering::SeqCst)
    }

    /// The area's newest picture, read back from the card: four bytes a pixel, blue, green,
    /// red and alpha, top row first. For the gates; a recording never reads a picture back.
    pub fn picture(&self) -> Result<Vec<u8>, String> {
        let width = self.shared.area.width as usize;
        let mut bgra = vec![0u8; width * self.shared.area.height as usize * 4];
        unsafe {
            let context = &self.shared.context;
            context.CopyResource(&self.staging, &self.shared.latest);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .step("the picture read back from the card")?;
            for (n, row) in bgra.chunks_exact_mut(width * 4).enumerate() {
                std::ptr::copy_nonoverlapping(
                    (mapped.pData as *const u8).add(n * mapped.RowPitch as usize),
                    row.as_mut_ptr(),
                    row.len(),
                );
            }
            context.Unmap(&self.staging, 0);
        }
        Ok(bgra)
    }
}

impl Drop for Frames<'_> {
    /// The session first, then the handler, then the pool.
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.RemoveFrameArrived(self.token);
        let _ = self.item.RemoveClosed(self.closing);
        let _ = self.pool.Close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The display that holds the desktop's own corner.
    fn display() -> DesktopRect {
        Area::of(DesktopRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        })
        .expect("a display at the desktop's corner")
        .display_rect
    }

    #[test]
    fn an_area_is_measured_in_its_display_s_own_pixels() {
        let whole = display();
        let area = Area::of(DesktopRect {
            x: whole.x + 7,
            y: whole.y + 9,
            width: 64,
            height: 64,
        })
        .expect("an area inside the display");
        assert_eq!(
            (
                area.inside.x,
                area.inside.y,
                area.inside.width,
                area.inside.height
            ),
            (7, 9, 64, 64)
        );
        assert_eq!(area.display_rect, whole);
    }

    #[test]
    fn an_area_that_leaves_its_display_or_lies_on_none_is_refused() {
        let whole = display();
        let over_the_edge = DesktopRect {
            x: whole.x + whole.width as i32 - 10,
            y: whole.y,
            width: 64,
            height: 64,
        };
        assert!(Area::of(over_the_edge).is_err());
        let nowhere = DesktopRect {
            x: 40_000_000,
            y: 40_000_000,
            width: 64,
            height: 64,
        };
        assert!(Area::of(nowhere).is_err());
    }

    #[test]
    fn windows_clock_is_read_in_ten_millionths_of_a_second() {
        let before = now();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let passed = now() - before;
        assert!(
            (150_000..2_000_000).contains(&passed),
            "{passed} ten-millionths in twenty milliseconds"
        );
    }
}
