//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile::LogFile: lazy session log writer; `None` when the sink is disabled or failed to open

/// Lazy session log writer; `None` when the sink is disabled or failed to open.
pub(in crate::IPC::DevLog::Output::Sink::WriteToFile) static Static: OnceLock<
	Mutex<Option<BufWriter<File>>>,
> = OnceLock::new();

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
