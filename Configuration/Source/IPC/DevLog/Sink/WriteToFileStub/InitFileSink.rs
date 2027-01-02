//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile (stub)::InitFileSink: return the shared empty writer slot; never touches the filesystem

/// Return the shared empty writer slot; never touches the filesystem.
pub(in crate::IPC::DevLog) fn Fn() -> &'static Mutex<Option<BufWriter<File>>> {
	Empty.get_or_init(|| Mutex::new(None))
}

use std::{
	fs::File,
	io::BufWriter,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::Sink::WriteToFileStub::Empty::Static as Empty;
