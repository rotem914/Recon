//! Windows' own notification (the plan's 3.14, D10; step S5.16): shown when an export to
//! Drive ends, since an upload can end long after Recon was put away.
//!
//! A program that is not installed as a package shows no notification until Windows knows
//! it by a name of its own. That name is one entry in the user's own part of the registry,
//! written the first time a notification is shown, with the name Recon and its icon; the
//! tray's Default apps item is where Recon's other entries there are made, and
//! `registration::unregister` takes this one away with them.

use windows::core::HSTRING;
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

use crate::registration::{write, Entry};

/// The checks show none: a notification is the user's own screen and his own registry,
/// and a check has no business in either. What would have been shown is logged.
static QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(feature = "stage0-checks")]
pub fn quiet(quiet: bool) {
    QUIET.store(quiet, std::sync::atomic::Ordering::SeqCst);
}

/// The name Windows knows Recon's notifications by.
pub const IDENTITY: &str = "com.rotem.recon";

pub fn key() -> String {
    format!("Software\\Classes\\AppUserModelId\\{IDENTITY}")
}

/// A text as it stands inside the notification's XML.
fn plain(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The notification as Windows reads it: a title and a line under it.
pub fn xml(title: &str, line: &str) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        plain(title),
        plain(line)
    )
}

/// Windows is told who Recon is, with its icon written once beside the documents.
fn identify() -> Result<(), String> {
    write(&Entry {
        key: key(),
        name: Some("DisplayName".into()),
        value: "Recon".into(),
    })?;
    if let Some(folder) = crate::store::root()
        .ok()
        .and_then(|root| root.parent().map(|above| above.to_path_buf()))
    {
        let icon = folder.join("icon.png");
        if !icon.exists() {
            let _ = std::fs::write(&icon, include_bytes!("../../icons/icon.png"));
        }
        if icon.exists() {
            write(&Entry {
                key: key(),
                name: Some("IconUri".into()),
                value: icon.display().to_string(),
            })?;
        }
    }
    Ok(())
}

/// Shows a notification. A Windows that will not show it is no failure of what it tells
/// of: the reason goes to the log, and Recon's own line has said the same.
pub fn show(title: &str, line: &str) {
    if QUIET.load(std::sync::atomic::Ordering::SeqCst) {
        crate::log(&format!("notification, not shown by a check: {title}"));
        return;
    }
    let shown = (|| -> Result<(), String> {
        identify()?;
        let said = |err: windows::core::Error| err.message();
        let document = XmlDocument::new().map_err(said)?;
        document
            .LoadXml(&HSTRING::from(xml(title, line)))
            .map_err(said)?;
        let toast = ToastNotification::CreateToastNotification(&document).map_err(said)?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(IDENTITY))
            .map_err(said)?
            .Show(&toast)
            .map_err(said)
    })();
    match shown {
        Ok(()) => crate::log(&format!("notification shown: {title}")),
        Err(err) => crate::log(&format!("notification NOT shown: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notifications_words_cannot_break_its_xml() {
        let made = xml("Recon", "\"A & B\" <c>.mp4 is in Google Drive");
        assert_eq!(
            made,
            "<toast><visual><binding template=\"ToastGeneric\"><text>Recon</text><text>&quot;A &amp; B&quot; &lt;c&gt;.mp4 is in Google Drive</text></binding></visual></toast>"
        );
        assert_eq!(key(), "Software\\Classes\\AppUserModelId\\com.rotem.recon");
    }
}
