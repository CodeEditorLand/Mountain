//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile::ResolveLogDirectory: log directory under the app-data prefix (or temp fallback) and the session stamp

/// Log directory under the app-data prefix (or temp fallback) and the session
/// stamp.
pub(in crate::IPC::DevLog::Output::Sink::WriteToFile) fn Fn() -> PathBuf {
	let Stamp = SessionTimestamp::Fn();

	(match AppDataPrefix::Fn() {
		Some(Prefix) => {
			PathBuf::from(Prefix)
				.join(Common::Profile::Layout::Runtime::LogsDirectory::Const)
		},

		None => std::env::temp_dir().join("land-editor-logs"),
	})
	.join(Stamp)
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
};
