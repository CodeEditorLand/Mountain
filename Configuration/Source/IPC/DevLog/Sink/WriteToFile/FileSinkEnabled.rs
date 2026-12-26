/// Whether the `Record`/`Trace` environment enables the file sink.
pub(in crate::IPC::DevLog::Output::Sink::WriteToFile) fn Fn() -> bool {

	static Enabled:OnceLock<bool> = OnceLock::new();

	*Enabled.get_or_init(|| {
		match std::env::var(Diagnostics::Trace::Variable_Record::Const) {
			Ok(Value) => matches!(Value.as_str(), "1" | "true" | "yes" | "on"),
			Err(_) => {
				cfg!(debug_assertions)

					&& std::env::var(Diagnostics::Trace::Variable_Trace::Const)
						.is_ok()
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
