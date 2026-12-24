//! # LibraryMountain::IPC::DevLog::Sink::InitEager: eager dev-log sink init
//!
//! ## Contract
//!
//! - `Fn()`: calls `WriteToFile::InitFileSink::Fn()` and discards the result,
//!   forcing lazy sink creation before the first log line.
//! - `MUST` be safe to call repeatedly (`WriteToFile::InitFileSink::Fn` is backed
//!   by `OnceLock`).
//!
//! ## Limits
//!
//! - Initialisation errors are ignored; this does not guarantee a sink exists.

/// Initialise the dev-log file sink eagerly; errors are ignored.
pub fn Fn() { let _ = WriteToFile::InitFileSink::Fn(); }

use crate::IPC::DevLog::Sink::WriteToFile;
