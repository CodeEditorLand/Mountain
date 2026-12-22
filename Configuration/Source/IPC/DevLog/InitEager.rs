//! # LibraryMountain::IPC::DevLog::InitEager: eager dev-log sink init
//!
//! ## Contract
//!
//! - `Fn()`: calls `WriteToFile::InitFileSink()` and discards the result,
//!   forcing lazy sink creation before the first log line.
//! - `MUST` be safe to call repeatedly (`WriteToFile::InitFileSink` is backed
//!   by `OnceLock`).
//!
//! ## Limits
//!
//! - Initialisation errors are ignored; this does not guarantee a sink exists.

use crate::IPC::DevLog::WriteToFile;

/// Initialise the dev-log file sink eagerly; errors are ignored.
pub fn Fn() { let _ = WriteToFile::InitFileSink(); }
