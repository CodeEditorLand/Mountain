//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Capture::ScreenCapture: captures the screen or a window
//!
//! ## Contract
//!
//! - `Get_Screenshot(Arguments) -> Result<Value, String>`: on macOS runs
//!   `screencapture -x -t png` with `-R x,y,w,h` when argument 0 carries a
//!   positive `width`/`height`, and returns the PNG as a JSON array of `u8`.
//! - `Capture_App_Window(Arguments) -> Result<Value, String>`: on macOS runs
//!   `screencapture -x -l <id> -t png` for argument 0's `id` and returns the
//!   PNG as a JSON array of `u8`.
//! - `MUST` answer `null` for a non-macOS host, a missing window id, a failed
//!   capture or an unreadable target file (mechanism: `#[cfg]` arm, `match`
//!   arms and `Ok(Value::Null)`).
//! - `MUST` ignore a rectangle with zero width or height and capture the full
//!   screen (mechanism: `if Width > 0.0 && Height > 0.0`).
//!
//! ## Limits
//!
//! - Does not report capture errors; failures are indistinguishable from a
//!   missing window id.
//! - Uses a single temp path keyed only by process id, so concurrent captures
//!   in one process share it.
//! - `options` in either argument is ignored.
//!
//! Cohesive mechanism: both public handlers share the private `Capture`
//! helper that builds the temp path and runs `screencapture`.

pub mod Capture;

pub mod Get_Screenshot;

pub mod Capture_App_Window;
