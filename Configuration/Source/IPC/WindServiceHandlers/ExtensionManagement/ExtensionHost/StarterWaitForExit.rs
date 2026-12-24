//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterWaitForExit: `extensionHostStarter:waitForExit` handler
//!
//! ## Contract
//!
//! - `Fn::Fn(_Arguments) -> Result<Value, String>`: waits until the Cocoon PID
//!   disappears or changes, polling every `Poll_Millis::Const` (250 ms) for up
//!   to `Cap_Seconds::Const` (30 s), and answers `{ "code": null, "signal":
//!   null }`.
//! - `MUST` answer immediately when no Cocoon PID exists and answer the same
//!   shape at the 30 s cap.
//!
//! ## Limits
//!
//! - Does not report the real exit code or signal; both stay `null`.
//! - Never returns `Err` and ignores `_Arguments`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "StarterWaitForExit/Cap_Seconds.rs"]
pub mod Cap_Seconds;

#[path = "StarterWaitForExit/Poll_Millis.rs"]
pub mod Poll_Millis;

#[path = "StarterWaitForExit/Fn.rs"]
pub mod Fn;
