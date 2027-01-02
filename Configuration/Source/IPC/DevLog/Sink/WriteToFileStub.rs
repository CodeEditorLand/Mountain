//! # LibraryMountain::IPC::DevLog::Sink::WriteToFileStub: no-op file-sink stub for builds without the `DevLog` feature
//!
//! ## Contract
//!
//! - `Fn(Line)`: does nothing; the session file sink does not exist in a build
//!   without the `DevLog` Cargo feature.
//! - `InitFileSink::Fn() -> &'static Mutex<Option<BufWriter<File>>>`: returns a
//!   shared empty slot so `InitEager::Fn` and the diagnostics helpers keep
//!   compiling without creating any directory or file.
//!
//! ## Limits
//!
//! - No `[DEV:` literal, log directory resolution or file open survives
//!   compilation in this configuration; the real sink is `WriteToFile.rs`
//!   behind `#[cfg(feature = "DevLog")]`.

/// Append `Line` to the session log if the sink is open; no-op without
/// `DevLog`.
pub fn Fn(_Line: &str) {}

#[path = "WriteToFileStub/Empty.rs"]
pub mod Empty;

#[path = "WriteToFileStub/InitFileSink.rs"]
pub mod InitFileSink;

use std::{
	fs::File,
	io::BufWriter,
	sync::{Mutex, OnceLock},
};
