//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener: shared OS URI opener
//!
//! ## Contract
//!
//! - `Open_Detached(URI) -> Result<(), String>`: spawns the platform opener
//!   without waiting (`open` on macOS, `cmd /C start "" <uri>` on Windows,
//!   `xdg-open` elsewhere); `Err` carries the spawn error.
//! - `Open_And_Wait(URI) -> Result<(), String>`: runs the platform opener and
//!   checks its exit status: macOS `open`, Windows `cmd /c start`, Linux tries
//!   `xdg-open`, `gnome-open`, `kde-open`, `x-www-browser` in order. Error
//!   messages: `Failed to execute open command: <err>`, `Failed to open URL:
//!   <stderr>`, `Failed to execute start command: <err>`, `Failed to open URL
//!   with any handler: <err>`.
//! - `MUST NOT` validate schemes: callers refuse `file://` and empty URIs.
//!
//! ## Limits
//!
//! - `Open_Detached` never learns whether the handler succeeded after spawn.
//! - `Open_And_Wait` on Linux stops at the first handler that exits zero and
//!   otherwise reports the last spawn error (a handler that spawns but exits
//!   non-zero does not update the error).

pub mod Open_Detached;

pub mod Open_And_Wait;
