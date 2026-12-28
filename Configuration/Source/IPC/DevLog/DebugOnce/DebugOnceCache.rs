/// Process-wide set of keys already emitted.
pub(in crate::IPC::DevLog::Support::DebugOnce) static Static:OnceLock<
	Mutex<HashSet<String>>,

> = OnceLock::new();

use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};

use crate::IPC::DevLog::{IsEnabled, Sink::WriteToFile};
