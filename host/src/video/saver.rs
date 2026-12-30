//! The screen saver while a recording runs (C30, Rotem's call of 2026-12-29: held off).
//!
//! Asking Windows to keep the display on does not hold a screen saver back: one came on
//! forty seconds into a recording that was asking. So from the release to the end the
//! recorder switches the screen saver off, and back on after. The switch is for this
//! sign-in only. What the person chose in Windows is never written to, and it is read
//! again before anything is switched back on, so a screen saver the person turned off in
//! the meantime stays off. A screen saver set by a rule for the computer is always put
//! back.
//!
//! A note beside the working file says that a recording switched it off. A recording that
//! died in the middle leaves the note, and the next start puts the screen saver back
//! (`engine::recover`).

use std::path::Path;

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETSCREENSAVEACTIVE, SPI_GETSCREENSAVERRUNNING,
    SPI_GETSCREENSAVETIMEOUT, SPI_SETSCREENSAVEACTIVE, SYSTEM_PARAMETERS_INFO_ACTION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

/// The note a recording leaves in its folder while it holds the screen saver off.
pub const NOTE: &str = "recording.saver";

/// One of Windows' own figures about the screen saver, as it stands for this sign-in.
fn asked(what: SYSTEM_PARAMETERS_INFO_ACTION) -> Option<u32> {
    let mut value = 0u32;
    unsafe {
        SystemParametersInfoW(
            what,
            0,
            Some((&mut value as *mut u32).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok()
    .then_some(value)
}

/// Whether Windows would start a screen saver, for this sign-in.
pub fn on() -> bool {
    asked(SPI_GETSCREENSAVEACTIVE).is_some_and(|on| on != 0)
}

/// Whether a screen saver is on the screen now.
pub fn running() -> bool {
    asked(SPI_GETSCREENSAVERRUNNING).is_some_and(|running| running != 0)
}

/// How long Windows waits without a touch before it starts one, in seconds.
pub fn wait() -> Option<u32> {
    asked(SPI_GETSCREENSAVETIMEOUT)
}

/// How long nobody has touched the computer, in seconds.
pub fn untouched() -> f64 {
    let mut last = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut last) }.as_bool() {
        return 0.0;
    }
    f64::from(unsafe { GetTickCount() }.wrapping_sub(last.dwTime)) / 1000.0
}

/// Whether a screen saver is switched on where Windows keeps the choice, which a switch for
/// this sign-in never writes to. A rule set for the computer wins over the person's own
/// choice, as it does in Windows; and with nothing written either way it is taken to be on,
/// since this is asked only about a screen saver that was on.
pub fn chosen() -> bool {
    kept(w!(
        "Software\\Policies\\Microsoft\\Windows\\Control Panel\\Desktop"
    ))
    .or_else(|| kept(w!("Control Panel\\Desktop")))
    .unwrap_or(true)
}

/// What one place in the registry says of the screen saver; None where it says nothing.
fn kept(place: PCWSTR) -> Option<bool> {
    let mut text = [0u16; 8];
    let mut bytes = std::mem::size_of_val(&text) as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            place,
            w!("ScreenSaveActive"),
            RRF_RT_REG_SZ,
            None,
            Some(text.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    read.is_ok().then(|| is_yes(&text))
}

/// Windows writes the choice as the text 1 or 0.
fn is_yes(text: &[u16]) -> bool {
    text.first() == Some(&u16::from(b'1')) && text.get(1).is_none_or(|next| *next == 0)
}

/// Switches the screen saver on or off for this sign-in, and says whether Windows took it.
/// Nothing is written to what the person chose.
pub fn switch(on: bool) -> bool {
    unsafe {
        SystemParametersInfoW(
            SPI_SETSCREENSAVEACTIVE,
            u32::from(on),
            None,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok()
}

/// From here no screen saver starts. The note is written first: a recording that dies
/// between the two leaves a note and nothing switched, never the other way round. Says
/// whether this recording is the one holding it off.
pub fn hold(folder: &Path) -> bool {
    if !on() || std::fs::write(folder.join(NOTE), "").is_err() {
        return false;
    }
    if switch(false) {
        return true;
    }
    let _ = std::fs::remove_file(folder.join(NOTE));
    false
}

/// The screen saver is let back, when a recording in this folder switched it off and the
/// person still has one chosen. Says whether there was a note.
pub fn back(folder: &Path) -> bool {
    let note = folder.join(NOTE);
    if !note.exists() {
        return false;
    }
    if chosen() {
        switch(true);
    }
    let _ = std::fs::remove_file(note);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_choice_is_read_as_windows_writes_it() {
        let text = |words: &str| -> Vec<u16> { words.encode_utf16().chain([0]).collect() };
        assert!(is_yes(&text("1")));
        assert!(!is_yes(&text("0")));
        assert!(!is_yes(&text("")));
        assert!(!is_yes(&text("10")));
        assert!(!is_yes(&[]));
    }
}
