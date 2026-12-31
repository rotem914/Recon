//! The clipboard, published from the host and never from the web view (part 5).
//!
//! Three formats go up together, so the two paste destinations the plan names and the
//! ordinary Windows applications all find one they read: `PNG`, the registered format a
//! Chromium-based page reads first and the only one that carries the image losslessly;
//! `CF_DIBV5`, the system bitmap with an alpha channel; and `CF_DIB`, the plain bitmap
//! that every old application reads, flattened over white because those readers ignore
//! alpha. Which of the three each destination actually took is what S0.6 records.

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BITMAPV5HEADER, BI_BITFIELDS, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
#[cfg(feature = "stage0-checks")]
use windows::Win32::System::Ole::CF_HDROP;
use windows::Win32::System::Ole::{CF_DIB, CF_DIBV5, CF_UNICODETEXT};

/// What went up, for the log and the S0.6 record.
#[derive(Debug, serde::Serialize)]
pub struct Published {
    pub formats: Vec<&'static str>,
    pub png_bytes: usize,
    pub encode_ms: u128,
    pub publish_ms: u128,
}

/// 'sRGB' as the V5 header wants it, the one colour space every output is in (§3.7).
const LCS_SRGB: u32 = 0x7352_4742;

/// The registered name Chromium, Office and the .NET clipboard all use for a PNG.
fn png_format() -> u32 {
    let name: Vec<u16> = "PNG\0".encode_utf16().collect();
    unsafe { RegisterClipboardFormatW(windows::core::PCWSTR(name.as_ptr())) }
}

/// How often this Recon has opened the clipboard, for the checks: Windows' own counter moves
/// for every program there is.
#[cfg(feature = "stage0-checks")]
pub static OPENED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// One thread of this program at the clipboard at a time. Windows lets a second thread of
/// the same program open a clipboard the first has open with no window of its own, and
/// then one's emptying frees what the other is reading: the heap is corrupted and the
/// program ends (found on 2026-12-30, when a copy met a read; `race_check` makes them meet).
static GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The clipboard held open for the length of one publish or one read, released on every
/// exit path. The gate is let go after the clipboard is closed.
struct Open {
    _gate: std::sync::MutexGuard<'static, ()>,
}

impl Open {
    fn acquire() -> Result<Open, String> {
        // A thread that panicked at the clipboard left nothing of its own in the gate.
        let gate = GATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Another application can hold the clipboard for a few milliseconds after its own
        // copy; ten short retries cover that without ever waiting on a stuck one for long.
        let mut last = None;
        for _ in 0..10 {
            match unsafe { OpenClipboard(None) } {
                Ok(()) => {
                    #[cfg(feature = "stage0-checks")]
                    OPENED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    return Ok(Open { _gate: gate });
                }
                Err(err) => {
                    last = Some(err);
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
            }
        }
        Err(format!(
            "the clipboard could not be opened: {}",
            last.map(|e| e.to_string()).unwrap_or_default()
        ))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

/// Copies bytes into a movable global block and hands it to the clipboard, which owns it
/// from then on. On a failed handover the block is freed here.
fn set(format: u32, bytes: &[u8]) -> Result<(), String> {
    unsafe {
        let block: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).map_err(|e| e.to_string())?;
        let target = GlobalLock(block);
        if target.is_null() {
            let _ = GlobalFree(Some(block));
            return Err("the clipboard block could not be locked".into());
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), target as *mut u8, bytes.len());
        let _ = GlobalUnlock(block);
        if let Err(err) = SetClipboardData(format, Some(HANDLE(block.0))) {
            let _ = GlobalFree(Some(block));
            return Err(format!("the clipboard refused format {format}: {err}"));
        }
    }
    Ok(())
}

/// Bottom-up BGRA rows, which is the only pixel order a DIB has.
fn bottom_up_bgra(rgba: &[u8], width: u32, height: u32, flatten_over_white: bool) -> Vec<u8> {
    let row = width as usize * 4;
    let mut out = Vec::with_capacity(rgba.len());
    for y in (0..height as usize).rev() {
        for px in rgba[y * row..(y + 1) * row].as_chunks::<4>().0 {
            let (r, g, b, a) = (px[0] as u32, px[1] as u32, px[2] as u32, px[3] as u32);
            if flatten_over_white && a < 255 {
                let over = |c: u32| ((c * a + 255 * (255 - a) + 127) / 255) as u8;
                out.extend_from_slice(&[over(b), over(g), over(r), 255]);
            } else {
                out.extend_from_slice(&[b as u8, g as u8, r as u8, a as u8]);
            }
        }
    }
    out
}

fn dib_v5(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let pixels = bottom_up_bgra(rgba, width, height, false);
    let header = BITMAPV5HEADER {
        bV5Size: std::mem::size_of::<BITMAPV5HEADER>() as u32,
        bV5Width: width as i32,
        bV5Height: height as i32,
        bV5Planes: 1,
        bV5BitCount: 32,
        bV5Compression: BI_BITFIELDS,
        bV5SizeImage: pixels.len() as u32,
        bV5RedMask: 0x00FF_0000,
        bV5GreenMask: 0x0000_FF00,
        bV5BlueMask: 0x0000_00FF,
        bV5AlphaMask: 0xFF00_0000,
        bV5CSType: LCS_SRGB,
        ..Default::default()
    };
    let mut out = Vec::with_capacity(std::mem::size_of::<BITMAPV5HEADER>() + pixels.len());
    out.extend_from_slice(unsafe { as_bytes(&header) });
    out.extend_from_slice(&pixels);
    out
}

fn dib_plain(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let pixels = bottom_up_bgra(rgba, width, height, true);
    let header = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: width as i32,
        biHeight: height as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: pixels.len() as u32,
        ..Default::default()
    };
    let mut out = Vec::with_capacity(std::mem::size_of::<BITMAPINFOHEADER>() + pixels.len());
    out.extend_from_slice(unsafe { as_bytes(&header) });
    out.extend_from_slice(&pixels);
    out
}

/// The bytes of a plain-old-data header. Both headers are `repr(C)` with no padding.
unsafe fn as_bytes<T>(value: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(value as *const T as *const u8, std::mem::size_of::<T>()) }
}

/// Encodes the composite once as PNG and publishes all three formats in one clipboard
/// transaction. Every format is built before the clipboard is touched, so the likely
/// failure, an encode that fails, leaves the previous contents in place; a handover that
/// fails after the clipboard was emptied leaves it empty and is reported as an error, and
/// the page shows success only on success (§3.6).
pub fn publish(rgba: &[u8], width: u32, height: u32) -> Result<Published, String> {
    if rgba.len() != width as usize * height as usize * 4 {
        return Err(format!("{} bytes is not {width}x{height} RGBA", rgba.len()));
    }
    let started = std::time::Instant::now();
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|err| format!("the PNG did not encode: {err}"))?;
    let v5 = dib_v5(rgba, width, height);
    let plain = dib_plain(rgba, width, height);
    let encode_ms = started.elapsed().as_millis();

    let started = std::time::Instant::now();
    let _open = Open::acquire()?;
    unsafe { EmptyClipboard() }.map_err(|e| format!("the clipboard could not be emptied: {e}"))?;
    set(png_format(), &png)?;
    set(CF_DIBV5.0 as u32, &v5)?;
    set(CF_DIB.0 as u32, &plain)?;
    Ok(Published {
        formats: vec!["PNG", "CF_DIBV5", "CF_DIB"],
        png_bytes: png.len(),
        encode_ms,
        publish_ms: started.elapsed().as_millis(),
    })
}

/// The colour picker's HEX (Rotem, 2026-09-18): one short line of text, the only text the
/// host ever publishes. Built before the clipboard is touched, as the image is.
pub fn publish_text(text: &str) -> Result<(), String> {
    let bytes: Vec<u8> = text
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    let _open = Open::acquire()?;
    unsafe { EmptyClipboard() }.map_err(|e| format!("the clipboard could not be emptied: {e}"))?;
    set(CF_UNICODETEXT.0 as u32, &bytes)
}

use image::ImageEncoder;

/// A registered clipboard format, by the name Windows and its programs know it under.
#[cfg(feature = "stage0-checks")]
fn named_format(name: &str) -> u32 {
    let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { RegisterClipboardFormatW(windows::core::PCWSTR(name.as_ptr())) }
}

#[cfg(feature = "stage0-checks")]
const DROP_EFFECT: &str = "Preferred DropEffect";
#[cfg(feature = "stage0-checks")]
const NOT_MONITORED: &str = "ExcludeClipboardContentFromMonitorProcessing";
#[cfg(feature = "stage0-checks")]
const IN_HISTORY: &str = "CanIncludeInClipboardHistory";
#[cfg(feature = "stage0-checks")]
const IN_CLOUD: &str = "CanUploadToCloudClipboard";

/// A file on the clipboard, the way Explorer and a browser put one there (the recording
/// plan's 3.9; S5.12): its path, and the hint that a paste copies it and never moves it.
/// The third kind of publish, in the same single transaction as the other two, and built
/// before the clipboard is touched. With `in_history` off, Windows is told in its own
/// documented formats to keep it out of the clipboard's history and of the synced one.
#[cfg(feature = "stage0-checks")]
pub fn publish_file(path: &std::path::Path, in_history: bool) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    // DROPFILES: where the names start, a point, whether it is the non-client's, and that
    // the names are wide; then the path, ended twice.
    let mut drop: Vec<u8> = Vec::new();
    for field in [20u32, 0, 0, 0, 1] {
        drop.extend(field.to_le_bytes());
    }
    drop.extend(
        path.as_os_str()
            .encode_wide()
            .chain([0, 0])
            .flat_map(u16::to_le_bytes),
    );
    let (effect, hdrop) = (named_format(DROP_EFFECT), CF_HDROP.0 as u32);
    let kept_out = [NOT_MONITORED, IN_HISTORY, IN_CLOUD].map(named_format);
    let _open = Open::acquire()?;
    unsafe { EmptyClipboard() }.map_err(|e| format!("the clipboard could not be emptied: {e}"))?;
    set(hdrop, &drop)?;
    // DROPEFFECT_COPY.
    set(effect, &1u32.to_le_bytes())?;
    if !in_history {
        for format in kept_out {
            set(format, &0u32.to_le_bytes())?;
        }
    }
    Ok(())
}

/// The files the clipboard names now, with what it says of them.
#[cfg(feature = "stage0-checks")]
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Files {
    pub paths: Vec<std::path::PathBuf>,
    /// The drop effect: 1 is copy, 2 is move.
    pub effect: Option<u32>,
    /// What it says of the clipboard's history and of the synced clipboard, where it says.
    pub in_history: Option<u32>,
    pub in_cloud: Option<u32>,
    pub not_monitored: bool,
}

/// What the clipboard says of files now; none when it cannot be opened, which is not the
/// same as naming none. The outbox reads it to know which copy is still wanted: the one
/// place the product reads the clipboard, and only for names.
#[cfg(feature = "stage0-checks")]
pub fn files() -> Option<Files> {
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::DataExchange::{GetClipboardData, IsClipboardFormatAvailable};
    use windows::Win32::System::Memory::GlobalSize;
    let _open = Open::acquire().ok()?;
    let bytes_of = |format: u32| unsafe {
        let handle = GetClipboardData(format).ok()?;
        let block = HGLOBAL(handle.0);
        let size = GlobalSize(block);
        let from = GlobalLock(block);
        if from.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(from as *const u8, size).to_vec();
        let _ = GlobalUnlock(block);
        Some(bytes)
    };
    let number = |name: &str| {
        bytes_of(named_format(name))
            .filter(|bytes| bytes.len() >= 4)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    };
    let mut files = Files {
        effect: number(DROP_EFFECT),
        in_history: number(IN_HISTORY),
        in_cloud: number(IN_CLOUD),
        not_monitored: unsafe { IsClipboardFormatAvailable(named_format(NOT_MONITORED)) }.is_ok(),
        ..Files::default()
    };
    if let Some(drop) = bytes_of(CF_HDROP.0 as u32) {
        let field = |at: usize| {
            drop.get(at..at + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        // Only wide names are read: every program of this century writes them.
        if let (Some(start), Some(1)) = (field(0), field(16)) {
            let wide: Vec<u16> = drop
                .get(start as usize..)
                .unwrap_or(&[])
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            files.paths = wide
                .split(|unit| *unit == 0)
                .take_while(|name| !name.is_empty())
                .map(|name| std::path::PathBuf::from(std::ffi::OsString::from_wide(name)))
                .collect();
        }
    }
    Some(files)
}

/// The text the clipboard holds now, as a paste would get it. Checks only.
#[cfg(feature = "stage0-checks")]
pub fn read_text() -> Result<String, String> {
    use windows::Win32::System::DataExchange::GetClipboardData;
    let _open = Open::acquire()?;
    unsafe {
        let handle = GetClipboardData(CF_UNICODETEXT.0 as u32)
            .map_err(|e| format!("the clipboard holds no text: {e}"))?;
        let block = HGLOBAL(handle.0);
        let source = GlobalLock(block) as *const u16;
        if source.is_null() {
            return Err("the clipboard's text could not be locked".into());
        }
        let mut len = 0;
        while *source.add(len) != 0 {
            len += 1;
        }
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(source, len));
        let _ = GlobalUnlock(block);
        Ok(text)
    }
}

/// What the clipboard holds now, read back the way a destination would. Checks only: the
/// product never reads the clipboard.
#[cfg(feature = "stage0-checks")]
pub struct ReadBack {
    pub png: Option<Vec<u8>>,
    pub dib_v5: bool,
    pub dib: bool,
}

#[cfg(feature = "stage0-checks")]
pub fn read_back() -> Result<ReadBack, String> {
    use windows::Win32::System::DataExchange::{GetClipboardData, IsClipboardFormatAvailable};
    use windows::Win32::System::Memory::GlobalSize;
    let _open = Open::acquire()?;
    let png = unsafe {
        match GetClipboardData(png_format()) {
            Ok(handle) => {
                let block = HGLOBAL(handle.0);
                let size = GlobalSize(block);
                let from = GlobalLock(block);
                if from.is_null() {
                    None
                } else {
                    let bytes = std::slice::from_raw_parts(from as *const u8, size).to_vec();
                    let _ = GlobalUnlock(block);
                    Some(bytes)
                }
            }
            Err(_) => None,
        }
    };
    Ok(ReadBack {
        png,
        dib_v5: unsafe { IsClipboardFormatAvailable(CF_DIBV5.0 as u32) }.is_ok(),
        dib: unsafe { IsClipboardFormatAvailable(CF_DIB.0 as u32) }.is_ok(),
    })
}

/// `--clipboard-race <seconds>`: one thread publishes a file again and again while another
/// reads what the clipboard says of files, as a copy at Stop and a sweep can meet. It
/// writes over the clipboard, so it is run only on a desktop of its own
/// (`host/checks/hidden.ps1`). It passes when the program is still there at the end.
#[cfg(feature = "stage0-checks")]
pub fn race_check(seconds: u64) -> i32 {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;
    let stop = Arc::new(AtomicBool::new(false));
    let counts = Arc::new([AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)]);
    let path = std::env::current_exe().unwrap_or_default();
    let writer = {
        let (stop, counts) = (stop.clone(), counts.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                if publish_file(&path, false).is_ok() {
                    counts[0].fetch_add(1, Ordering::SeqCst);
                }
            }
        })
    };
    let readers: Vec<_> = (0..2)
        .map(|_| {
            let (stop, counts) = (stop.clone(), counts.clone());
            std::thread::spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    match files() {
                        Some(files) if files.paths.len() == 1 => {
                            counts[1].fetch_add(1, Ordering::SeqCst);
                        }
                        _ => {
                            counts[2].fetch_add(1, Ordering::SeqCst);
                        }
                    }
                }
            })
        })
        .collect();
    std::thread::sleep(std::time::Duration::from_secs(seconds));
    stop.store(true, Ordering::SeqCst);
    let _ = writer.join();
    for reader in readers {
        let _ = reader.join();
    }
    println!(
        "pass a file published {} times while two threads read the clipboard: {} reads found its one path, {} found the clipboard between two publishes or busy, and the program is still here",
        counts[0].load(Ordering::SeqCst),
        counts[1].load(Ordering::SeqCst),
        counts[2].load(Ordering::SeqCst)
    );
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dib_is_bottom_up_bgra_and_the_plain_one_is_flattened() {
        // Two rows: top row red half-transparent, bottom row blue opaque.
        let rgba = [255, 0, 0, 128, 0, 0, 255, 255];
        let v5 = dib_v5(&rgba, 1, 2);
        assert_eq!(v5.len(), 124 + 8);
        assert_eq!(
            &v5[124..128],
            &[255, 0, 0, 255],
            "bottom row first, as BGRA"
        );
        assert_eq!(&v5[128..132], &[0, 0, 255, 128], "alpha kept");
        let plain = dib_plain(&rgba, 1, 2);
        assert_eq!(plain.len(), 40 + 8);
        assert_eq!(&plain[40..44], &[255, 0, 0, 255]);
        // 255 * 128/255 + 255 * 127/255 for the untouched channels: white shows through.
        assert_eq!(&plain[44..48], &[127, 127, 255, 255]);
    }
}
