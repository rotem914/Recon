//! Screen recording's ground: the gates of Stage 5, and nothing a product build has yet
//! (plans/2026-09-21-screen-recording-plan.md, step S5.1).
//!
//! The plan calls the feature recording. The code says video, because `settings.rs` has long
//! had a flag named RECORDING that means a shortcut is being picked.

pub mod bar;
pub mod boxes;
pub mod check;
pub mod colour;
pub mod cut;
pub mod document_check;
pub mod drive;
pub mod drive_check;
pub mod engine;
pub mod engine_check;
pub mod frames;
pub mod frames_check;
pub mod imports;
pub mod interface_check;
mod judge;
pub mod kept;
pub mod listen;
pub mod media;
pub mod mix;
pub mod net;
pub mod outbox;
pub mod path;
pub mod play_check;
pub mod reader;
pub mod record_check;
pub mod recorded;
mod saver;
pub mod screen_check;
pub mod secret;
pub mod serve;
pub mod session;
mod shrink;
pub mod sound;
pub mod sound_check;
pub mod still;
pub mod survive_check;
pub mod synthetic;
pub mod toast;
pub mod trim_check;
mod watch;

/// How many pictures a second a file holds, at every moment of it (the plan's 3.4), but for the
/// few sizes that would ask too much of a player at that rate (`path::Shape`).
pub const FPS: u32 = 30;
