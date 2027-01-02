//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile::InitFileSink: lazily open the session log and return the shared writer slot

/// Lazily open the session log and return the shared writer slot.
pub(in crate::IPC::DevLog) fn Fn() -> &'static Mutex<Option<BufWriter<File>>> {
	LogFile.get_or_init(|| {
		if !FileSinkEnabled() {
			return Mutex::new(None);
		}

		let Directory = ResolveLogDirectory();

		if create_dir_all(&Directory).is_err() {
			Hosted::BestEffort_Stderr!(
				"[DEV:LOG] Failed to create log directory {}\n",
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

				if let Err(Error) = Writer.write_all(Header.as_bytes()) {
					Hosted::BestEffort_Stderr!(
						"[DEV:LOG] Failed to write the log header to {}: {}\n",
						Path.display(),
						Error
					);
				}

				if let Err(Error) = Writer.flush() {
					Hosted::BestEffort_Stderr!(
						"[DEV:LOG] Failed to flush the log header to {}: {}\n",
						Path.display(),
						Error
					);
				}

				Hosted::BestEffort_Stderr!(
					"[DEV:LOG] File sink → {}\n",
					Path.display()
				);

				Mutex::new(Some(Writer))
			},
			Err(Error) => {
				Hosted::BestEffort_Stderr!(
					"[DEV:LOG] Failed to open {}: {}\n",
					Path.display(),
					Error
				);

				Mutex::new(None)
			},
		}
	})
}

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
	Sink::WriteToFile::{
		FileSinkEnabled::Fn as FileSinkEnabled,
		LogFile::Static as LogFile,
		ResolveLogDirectory::Fn as ResolveLogDirectory,
	},
};
