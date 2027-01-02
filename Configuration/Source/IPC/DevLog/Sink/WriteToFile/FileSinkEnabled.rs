//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile::FileSinkEnabled: whether the `Record`/`Trace` environment enables the file sink

/// Whether the `Record`/`Trace` environment enables the file sink.
pub(in crate::IPC::DevLog::Output::Sink::WriteToFile) fn Fn() -> bool {
	static Enabled: OnceLock<bool> = OnceLock::new();

	*Enabled.get_or_init(|| {
		match Hosted::Environment::Read::String(
			Diagnostics::Trace::Variable_Record::Const,
		) {
			Some(Value) => Hosted::Text::Truthy::Fn(&Value),
			None => {
				cfg!(debug_assertions)
					&& Hosted::Environment::Read::String(
						Diagnostics::Trace::Variable_Trace::Const,
					)
					.is_some()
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
};
