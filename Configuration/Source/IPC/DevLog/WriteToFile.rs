//! # LibraryMountain::IPC::DevLog::WriteToFile: session file sink
//!
//! ## Contract
//!
//! - `Fn(Line)`: appends `Line` plus a newline to `Mountain.dev.log` under
//!   `logs/<session stamp>` and flushes the buffered writer per line.
//! - `InitFileSink() -> &'static Mutex<Option<BufWriter<File>>>`: lazily
//!   creates the sink, writes a startup header, and returns the shared slot.
//! - `MUST` enable the sink when `Record`
//!   (`Common::Probe::Diagnostics::Variable_Record`) is `1`, `true`, `yes` or
//!   `on`, or when `Record` is unset and both debug assertions and any `Trace`
//!   (`Common::Probe::Diagnostics::Variable_Trace`) value hold.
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

use std::{
	fs::{File, OpenOptions, create_dir_all},
	io::{BufWriter, Write as IOWrite},
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use Common::Probe::Diagnostics;

use crate::IPC::DevLog::{AppDataPrefix, IsEnabled, IsShort, SessionTimestamp};

/// Lazy session log writer; `None` when the sink is disabled or failed to open.
static LogFile:OnceLock<Mutex<Option<BufWriter<File>>>> = OnceLock::new();

/// Append `Line` to the session log if the sink is open.
pub fn Fn(Line:&str) {

	let Sink = InitFileSink();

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

/// Lazily open the session log and return the shared writer slot.
pub(super) fn InitFileSink() -> &'static Mutex<Option<BufWriter<File>>> {

	LogFile.get_or_init(|| {
		if !FileSinkEnabled() {
			return Mutex::new(None);
		}

		let Directory = ResolveLogDirectory();

		if create_dir_all(&Directory).is_err() {
			eprintln!(
				"[DEV:LOG] Failed to create log directory {}",

				Directory.display()
			);

			return Mutex::new(None);
		}

		let Path = Directory.join("Mountain.dev.log");

		match OpenOptions::new().create(true).append(true).open(&Path) {
			Ok(File) => {
				let mut Writer = BufWriter::with_capacity(64 * 1024, File);

				let Header = format!(
					"# Land dev log - started {}, pid {}, short={}, \
					 ipc-enabled={}\n",
					SessionTimestamp::Fn(),

					std::process::id(),

					IsShort::Fn(),

					IsEnabled::Fn("ipc"),
				);

				let _ = Writer.write_all(Header.as_bytes());

				let _ = Writer.flush();

				eprintln!("[DEV:LOG] File sink → {}", Path.display());

				Mutex::new(Some(Writer))
			},
			Err(Error) => {
				eprintln!(
					"[DEV:LOG] Failed to open {}: {}",

					Path.display(),

					Error
				);

				Mutex::new(None)
			},
		}
	})
}

/// Whether the `Record`/`Trace` environment enables the file sink.
fn FileSinkEnabled() -> bool {

	static Enabled:OnceLock<bool> = OnceLock::new();

	*Enabled.get_or_init(|| {
		match std::env::var(Diagnostics::Variable_Record) {
			Ok(Value) => matches!(Value.as_str(), "1" | "true" | "yes" | "on"),
			Err(_) => {
				cfg!(debug_assertions)

					&& std::env::var(Diagnostics::Variable_Trace).is_ok()
			},
		}
	})
}

/// Log directory under the app-data prefix (or temp fallback) and the session
/// stamp.
fn ResolveLogDirectory() -> PathBuf {

	let Stamp = SessionTimestamp::Fn();

	(match AppDataPrefix::Fn() {
		Some(Prefix) => PathBuf::from(Prefix).join("logs"),

		None => std::env::temp_dir().join("land-editor-logs"),
	})
	.join(Stamp)
}
