//! What happens to the computer while a recording runs, heard through a window of the
//! recorder's own (the plan's 3.2 and 3.6; step S5.7).
//!
//! Windows tells windows, not programs: that the session was locked, that the displays
//! changed, that the computer is going to sleep or its display was switched off, that it is
//! shutting down. So the recorder has one window nobody sees, on a thread of its own, and
//! every one of those ends the recording through the one way down.
//!
//! The window is the recorder's and not the editor's on purpose. The request that Windows
//! wait while a recording is closed has to come from the thread that owns the window it
//! names, and the editor's window is on a thread Tauri owns. This one is asked about a
//! shutdown like every other top-level window, closes the recording before it answers, and
//! Tauri's thread is never held.

use windows::core::{w, GUID, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::System::Shutdown::{ShutdownBlockReasonCreate, ShutdownBlockReasonDestroy};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetMessageW, RegisterClassExW,
    TranslateMessage, DEVICE_NOTIFY_WINDOW_HANDLE, MSG, PBT_APMSUSPEND, PBT_POWERSETTINGCHANGE,
    WM_DISPLAYCHANGE, WM_ENDSESSION, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_WTSSESSION_CHANGE,
    WNDCLASSEXW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WTS_CONSOLE_DISCONNECT,
    WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK,
};

use super::engine::{engine, State, Why, LIMIT_SHUTTING_DOWN};

/// Windows' name for "the display this session is shown on": on, off or dimmed.
pub(super) const DISPLAY_STATE: GUID = GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);

const CLASS: PCWSTR = w!("ReconRecorderWatch");

/// What a notice means for a recording, if anything. Apart from the window so that it can be
/// held against Windows' own numbers without one.
pub(super) fn meaning(message: u32, wparam: usize, display: Option<u32>) -> Option<Why> {
    match message {
        // Locked, or the session taken off this screen: either way it is no longer his.
        WM_WTSSESSION_CHANGE => matches!(
            wparam as u32,
            WTS_SESSION_LOCK | WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT
        )
        .then_some(Why::Locked),
        WM_DISPLAYCHANGE => Some(Why::DisplayChanged),
        WM_POWERBROADCAST => match wparam as u32 {
            PBT_APMSUSPEND => Some(Why::Slept),
            // Zero is off; one is on and two is dimmed, and neither ends anything.
            PBT_POWERSETTINGCHANGE => (display == Some(0)).then_some(Why::DisplayOff),
            _ => None,
        },
        _ => None,
    }
}

unsafe extern "system" fn heard(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_QUERYENDSESSION => {
            // Windows is asked to wait, the recording is closed, and only then is it told
            // to go on. The file is left for the next start to keep (3.6).
            if matches!(engine().state(), State::Recording | State::Paused) {
                unsafe {
                    let _ = ShutdownBlockReasonCreate(window, w!("Recon is closing a recording"));
                    engine().stop_as(Why::ShuttingDown, LIMIT_SHUTTING_DOWN);
                    let _ = ShutdownBlockReasonDestroy(window);
                }
            }
            LRESULT(1)
        }
        WM_ENDSESSION => LRESULT(0),
        WM_WTSSESSION_CHANGE | WM_DISPLAYCHANGE | WM_POWERBROADCAST => {
            let display = (message == WM_POWERBROADCAST
                && wparam.0 as u32 == PBT_POWERSETTINGCHANGE
                && lparam.0 != 0)
                .then(|| unsafe {
                    let setting = lparam.0 as *const POWERBROADCAST_SETTING;
                    ((*setting).PowerSetting == DISPLAY_STATE && (*setting).DataLength >= 4)
                        .then(|| std::ptr::read_unaligned((*setting).Data.as_ptr().cast::<u32>()))
                })
                .flatten();
            if let Some(why) = meaning(message, wparam.0, display) {
                engine().down(why);
            }
            // A power notice wants a yes.
            if message == WM_POWERBROADCAST {
                return LRESULT(1);
            }
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Starts the thread and its window. They live as long as the process.
pub(super) fn start() {
    let started = std::thread::Builder::new()
        .name("recon-recorder-watch".to_string())
        .spawn(|| unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            RegisterClassExW(&WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(heard),
                hInstance: instance.into(),
                lpszClassName: CLASS,
                ..Default::default()
            });
            // A top-level window, never shown: a message-only one is told of none of this.
            let Ok(window) = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS,
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance.into()),
                None,
            ) else {
                eprintln!("the recorder has no window to hear Windows through");
                return;
            };
            if let Err(err) = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION) {
                eprintln!("the recorder will not hear of a lock: {err}");
            }
            if let Err(err) = RegisterPowerSettingNotification(
                HANDLE(window.0),
                &DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            ) {
                eprintln!("the recorder will not hear of the display switched off: {err}");
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        });
    if let Err(err) = started {
        eprintln!("no thread for the recorder to hear Windows on: {err}");
    }
}

/// The recorder's window, for a check that sends it what Windows would.
pub(super) fn window() -> Option<HWND> {
    unsafe { FindWindowW(CLASS, PCWSTR::null()) }.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_a_changed_display_sleep_and_a_display_switched_off_each_end_a_recording() {
        assert_eq!(meaning(WM_WTSSESSION_CHANGE, 7, None), Some(Why::Locked));
        assert_eq!(meaning(WM_WTSSESSION_CHANGE, 2, None), Some(Why::Locked));
        assert_eq!(
            meaning(WM_DISPLAYCHANGE, 32, None),
            Some(Why::DisplayChanged)
        );
        assert_eq!(meaning(WM_POWERBROADCAST, 4, None), Some(Why::Slept));
        assert_eq!(
            meaning(WM_POWERBROADCAST, 0x8013, Some(0)),
            Some(Why::DisplayOff)
        );
    }

    #[test]
    fn an_unlock_a_display_switched_on_or_dimmed_and_waking_up_end_nothing() {
        // Unlocked, and a session logged on to.
        assert_eq!(meaning(WM_WTSSESSION_CHANGE, 8, None), None);
        assert_eq!(meaning(WM_WTSSESSION_CHANGE, 5, None), None);
        assert_eq!(meaning(WM_POWERBROADCAST, 0x8013, Some(1)), None);
        assert_eq!(meaning(WM_POWERBROADCAST, 0x8013, Some(2)), None);
        // Another setting's change carries no display state.
        assert_eq!(meaning(WM_POWERBROADCAST, 0x8013, None), None);
        // Woken up, by itself and by a person.
        assert_eq!(meaning(WM_POWERBROADCAST, 18, None), None);
        assert_eq!(meaning(WM_POWERBROADCAST, 7, None), None);
    }
}
