//! Windows' own media parts, looked for when they are first wanted and never at startup.
//!
//! Windows' N and KN editions ship without Media Foundation. The three libraries are therefore
//! delay-loaded (`build.rs`), and a delay-loaded call whose library is missing ends the whole
//! process. So nothing here calls Media Foundation without a `Media`, and the only way to have
//! one is `Media::start`, which has found all three in Windows' own folder first.

use std::marker::PhantomData;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{ERROR_MOD_NOT_FOUND, HMODULE};
use windows::Win32::Media::MediaFoundation::{MFShutdown, MFStartup, MFSTARTUP_FULL, MF_VERSION};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::{LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

/// The libraries `build.rs` delay-loads. The two lists have to agree; `imports.rs` checks it.
pub const PARTS: [&str; 3] = ["mfplat.dll", "mfreadwrite.dll", "mf.dll"];

/// Why recording is not to be had on this computer.
#[derive(Debug, PartialEq)]
pub enum Unavailable {
    /// Windows does not have the library: an N or KN edition without its Media Feature Pack.
    Missing(String),
    /// The library is there and did not load or start, with Windows' own reason.
    Refused(String),
}

impl std::fmt::Display for Unavailable {
    /// The words a person would read. Provisional: no surface shows them before S5.11.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unavailable::Missing(_) => write!(
                f,
                "Recording needs Windows' Media Feature Pack, which this edition of Windows \
                 comes without. Add it in Windows' Settings, under Optional features."
            ),
            Unavailable::Refused(why) => {
                write!(f, "Windows' media parts did not start: {why}")
            }
        }
    }
}

/// Media Foundation, found and started on this thread. It stays on the thread that made it, and
/// everything made with it borrows it (`path.rs`, `Card`), so it cannot be let go before they
/// are.
pub struct Media {
    _this_thread: PhantomData<*const ()>,
}

impl Media {
    pub fn start() -> Result<Media, Unavailable> {
        Media::start_from(&PARTS)
    }

    /// The same with the libraries named by the caller, so a check can ask for one that no
    /// Windows has and meet what an N edition meets.
    pub fn start_from(parts: &[&str]) -> Result<Media, Unavailable> {
        for part in parts {
            find(part)?;
        }
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED)
                .ok()
                .map_err(|err| Unavailable::Refused(format!("this thread's COM: {err}")))?;
            if let Err(err) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
                CoUninitialize();
                return Err(Unavailable::Refused(err.to_string()));
            }
        }
        Ok(Media {
            _this_thread: PhantomData,
        })
    }
}

impl Drop for Media {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            CoUninitialize();
        }
    }
}

/// Loads one library from Windows' own folder and nowhere else, and keeps it for as long as
/// the process lives. The delay-load helper asks Windows for the same name later and is handed
/// this one, so a file of that name lying beside Recon is never picked up.
fn find(part: &str) -> Result<HMODULE, Unavailable> {
    let name = HSTRING::from(part);
    unsafe { LoadLibraryExW(PCWSTR(name.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }.map_err(
        |err| {
            if err.code() == ERROR_MOD_NOT_FOUND.to_hresult() {
                Unavailable::Missing(part.to_string())
            } else {
                Unavailable::Refused(format!("{part}: {err}"))
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_windows_does_not_have_is_missing_and_named_to_a_person_as_the_feature_pack() {
        let err = Media::start_from(&["mfplat-of-no-windows.dll"])
            .err()
            .expect("no such library");
        assert_eq!(
            err,
            Unavailable::Missing("mfplat-of-no-windows.dll".to_string())
        );
        assert!(err.to_string().contains("Media Feature Pack"));
    }
}
