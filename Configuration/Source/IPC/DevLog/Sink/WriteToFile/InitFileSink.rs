/// Lazily open the session log and return the shared writer slot.
pub(in crate::IPC::DevLog) fn Fn() -> &'static Mutex<Option<BufWriter<File>>> {
	LogFile.get_or_init(|| {
		if !FileSinkEnabled() {
			return Mutex::new(None);
		}

		let Directory = ResolveLogDirectory();

		if create_dir_all(&Directory).is_err() {
			let _ = std::io::Write::write_fmt(
				&mut std::io::stderr(),
				format_args!(
					"[DEV:LOG] Failed to create log directory {}\n",
					Directory.display()
				),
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

				let _ = std::io::Write::write_fmt(
					&mut std::io::stderr(),
					format_args!("[DEV:LOG] File sink → {}\n", Path.display()),
				);

				Mutex::new(Some(Writer))
			},
			Err(Error) => {
				let _ = std::io::Write::write_fmt(
					&mut std::io::stderr(),
					format_args!(
						"[DEV:LOG] Failed to open {}: {}\n",
						Path.display(),
						Error
					),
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
