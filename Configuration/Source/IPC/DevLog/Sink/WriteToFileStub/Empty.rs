//! # LibraryMountain::IPC::DevLog::Sink::WriteToFile (stub)::Empty: shared empty sink slot

/// Shared empty sink slot.
pub(in crate::IPC::DevLog::Output::Sink::WriteToFile) static Static: OnceLock<
	Mutex<Option<BufWriter<File>>>,
> = OnceLock::new();

use std::{
	fs::File,
	io::BufWriter,
	sync::{Mutex, OnceLock},
};
