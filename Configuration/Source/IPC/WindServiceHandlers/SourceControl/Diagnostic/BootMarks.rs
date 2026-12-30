//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks: boot performance-mark round-trip
//!
//! ## Contract
//!
//! - `Dispatch::Get::Fn(ApplicationHandle) -> Result<Value, String>`: emits
//!   `sky://diagnostic/get-boot-marks` with a fresh request id, parks a oneshot
//!   sender and waits up to 1500 ms for the webview's marks array.
//! - `Dispatch::Respond::Fn(Arguments) -> Result<Value, String>`: resolves the
//!   parked request named by `Arguments[0]` with `Arguments[1]` (default empty
//!   array) and answers `null`.
//! - `MUST` drop the pending entry and answer an empty array when the wait
//!   times out, the emit fails or the response channel closes.
//! - Refuses a response with no matching request id by logging and resolving
//!   nothing (mechanism: `Option` from `BBTreeMap::remove`).
//!
//! ## Limits
//!
//! - Never returns `Err`; failure paths answer an empty array or `null`.
//! - One pending table per process; responses are matched by request id only.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod State;

pub mod Dispatch;
