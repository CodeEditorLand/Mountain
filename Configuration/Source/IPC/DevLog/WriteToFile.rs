//! # Mountain::IPC::DevLog::WriteToFile
//!
//! ## What this is
//!
//! Appends a formatted line to the session's `Mountain.dev.log`: lazy file sink
//! (`LOG_FILE` once-lock), flushes per line for `tail -f`, writes a startup
//! header; enabled by `Record=1|true|yes|on` or, in debug builds, any `Trace`
//! env var; directory under `logs/{session stamp}`.
//!
//! ## What it refuses
//!
//! - `Record=0`, directory-create or file-open failures: sink becomes a no-op
//!   (errors printed to stderr).

use std::{
	fs::{File, OpenOptions, create_dir_all},
	io::{BufWriter, Write as IOWrite},
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::{AppDataPrefix, IsEnabled, IsShort, SessionTimestamp};

static LOG_FILE:OnceLock<Mutex<Option<BufWriter<File>>>> = OnceLock::new();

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

pub(super) fn InitFileSink() -> &'static Mutex<Option<BufWriter<File>>> {
	LOG_FILE.get_or_init(|| {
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

fn FileSinkEnabled() -> bool {
	static ENABLED:OnceLock<bool> = OnceLock::new();

	*ENABLED.get_or_init(|| {
		match std::env::var("Record") {
			Ok(Value) => matches!(Value.as_str(), "1" | "true" | "yes" | "on"),
			Err(_) => cfg!(debug_assertions) && std::env::var("Trace").is_ok(),
		}
	})
}

fn ResolveLogDirectory() -> PathBuf {
	let Stamp = SessionTimestamp::Fn();

	let Base = match AppDataPrefix::Fn() {
		Some(Prefix) => PathBuf::from(Prefix).join("logs"),

		None => std::env::temp_dir().join("land-editor-logs"),
	};

	Base.join(Stamp)
}
