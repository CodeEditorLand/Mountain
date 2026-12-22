//! # LibraryMountain::IPC::DevLog::WriteToFile (stub): compiled when `DevLog` is off
//!
//! ## Contract
//!
//! - `Fn(Line)`: does nothing; the session file sink does not exist in a build
//!   without the `DevLog` Cargo feature.
//! - `InitFileSink() -> &'static Mutex<Option<BufWriter<File>>>`: returns a
//!   shared empty slot so `InitEager::Fn` and the diagnostics helpers keep
//!   compiling without creating any directory or file.
//!
//! ## Limits
//!
//! - No `[DEV:` literal, log directory resolution or file open survives
//!   compilation in this configuration; the real sink is `WriteToFile.rs`
//!   behind `#[cfg(feature = "DevLog")]`.

use std::{
	fs::File,
	io::BufWriter,
	sync::{Mutex, OnceLock},
};

/// Shared empty sink slot.
static Empty:OnceLock<Mutex<Option<BufWriter<File>>>> = OnceLock::new();

/// Append `Line` to the session log if the sink is open; no-op without
/// `DevLog`.
pub fn Fn(_Line:&str) {}

/// Return the shared empty writer slot; never touches the filesystem.
pub(super) fn InitFileSink() -> &'static Mutex<Option<BufWriter<File>>> {

	Empty.get_or_init(|| Mutex::new(None))
}
