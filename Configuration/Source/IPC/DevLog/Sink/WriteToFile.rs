//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile: session file sink
//!
//! ## Contract
//!
//! - `Fn(Line)`: appends `Line` plus a newline to `Mountain.dev.log` under
//!   `logs/<session stamp>` and flushes the buffered writer per line.
//! - `InitFileSink::Fn() -> &'static Mutex<Option<BufWriter<File>>>`: lazily
//!   creates the sink, writes a startup header, and returns the shared slot.
//! - `MUST` enable the sink when `Record`
//!   (`Common::Probe::Diagnostics::Trace::Variable_Record::Const`) is `1`,
//!   `true`, `yes` or `on`, or when `Record` is unset and both debug assertions
//!   and any `Trace`
//!   (`Common::Probe::Diagnostics::Trace::Variable_Trace::Const`) value hold.
//! - `MUST` fall back to the temp directory under `land-editor-logs` when
//!   `AppDataPrefix::Fn()` is `None`.
//! - Refuses a sink when `Record` disables it, directory creation fails or the
//!   file cannot be opened (mechanism: `Option` becomes `None`; errors print to
//!   stderr).
//!
//! ## Limits
//!
//! - Write and flush errors are ignored after the sink opens.
//! - The sink decision is cached in `FileSinkEnabled` on first call.
//! - The file name `Mountain.dev.log` and the `Record`/`Trace` environment
//!   spellings are external contracts; the spellings are owned by
//!   `Common::Probe::Diagnostics`.

/// Append `Line` to the session log if the sink is open.
pub fn Fn(Line: &str) {
	let Sink = InitFileSink::Fn();

	match Sink.lock() {
		Ok(mut Guard) => {
			match Guard.as_mut() {
				Some(Writer) => {
					let _ = Writer.write_all(Line.as_bytes());

					if !Line.ends_with('\n') {
						let _ = Writer.write_all(b"\n");
					}

					let _ = Writer.flush();
				},

				None => {},
			}
		},

		Err(_) => {},
	}
}

#[path = "WriteToFile/LogFile.rs"]
pub mod LogFile;

#[path = "WriteToFile/InitFileSink.rs"]
pub mod InitFileSink;

#[path = "WriteToFile/FileSinkEnabled.rs"]
pub mod FileSinkEnabled;

#[path = "WriteToFile/ResolveLogDirectory.rs"]
pub mod ResolveLogDirectory;

use std::{
	fs::{File, OpenOptions, create_dir_all},
	io::{BufWriter, Write as IOWrite},
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use Common::Probe::Diagnostics;

use crate::IPC::DevLog::{
	IsEnabled,
	IsShort,
	Path::AppDataPrefix,
	SessionTimestamp,
};
