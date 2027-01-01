//! Screen recording (Stage 5; plans/2026-09-21-screen-recording-plan.md): in every build since
//! 2026-12-31, but for the gates that prove it, which only a build made with the checks has.
//!
//! The plan calls the feature recording. The code says video, because `settings.rs` has long
//! had a flag named RECORDING that means a shortcut is being picked.

// What only the checks ask of these parts, a reading, a name, a way to look, lies beside what
// they read, and a product build has no caller for it. Unused in every build is still an
// error: clippy runs with the checks in.
#![cfg_attr(not(feature = "stage0-checks"), allow(dead_code))]

pub mod bar;
pub mod boxes;
#[cfg(feature = "stage0-checks")]
pub mod check;
pub mod colour;
pub mod cut;
#[cfg(feature = "stage0-checks")]
pub mod document_check;
pub mod drive;
#[cfg(feature = "stage0-checks")]
pub mod drive_check;
pub mod engine;
#[cfg(feature = "stage0-checks")]
pub mod engine_check;
pub mod frames;
#[cfg(feature = "stage0-checks")]
pub mod frames_check;
#[cfg(feature = "stage0-checks")]
pub mod imports;
#[cfg(feature = "stage0-checks")]
pub mod interface_check;
#[cfg(feature = "stage0-checks")]
mod judge;
pub mod kept;
pub mod listen;
pub mod media;
pub mod mix;
pub mod net;
pub mod outbox;
pub mod path;
#[cfg(feature = "stage0-checks")]
pub mod play_check;
pub mod reader;
#[cfg(feature = "stage0-checks")]
pub mod record_check;
pub mod recorded;
pub mod rings;
#[cfg(feature = "stage0-checks")]
pub mod rings_check;
mod saver;
#[cfg(feature = "stage0-checks")]
pub mod screen_check;
pub mod secret;
pub mod serve;
pub mod session;
mod shrink;
pub mod smaller;
#[cfg(feature = "stage0-checks")]
pub mod smaller_check;
pub mod sound;
#[cfg(feature = "stage0-checks")]
pub mod sound_check;
pub mod still;
#[cfg(feature = "stage0-checks")]
pub mod survive_check;
#[cfg(feature = "stage0-checks")]
pub mod synthetic;
pub mod toast;
#[cfg(feature = "stage0-checks")]
pub mod trim_check;
mod watch;

/// How many pictures a second a file holds, at every moment of it (the plan's 3.4), but for the
/// few sizes that would ask too much of a player at that rate (`path::Shape`).
pub const FPS: u32 = 30;
