
use std::{
	fs::File,
	io::BufWriter,
	sync::{Mutex, OnceLock},
};


/// Shared empty sink slot.
pub(in crate::IPC::DevLog::Sink::WriteToFileStub) static Static:OnceLock<Mutex<Option<BufWriter<File>>>> = OnceLock::new();
