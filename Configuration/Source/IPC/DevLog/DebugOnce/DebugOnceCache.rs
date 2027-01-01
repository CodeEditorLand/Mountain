/// Process-wide set of keys already emitted.
pub(in crate::IPC::DevLog::Support::DebugOnce) static Static:OnceLock<
	Mutex<BBTreeSet<String>>,

> = OnceLock::new();

use std::sync::{Mutex, OnceLock};

use crate::IPC::DevLog::{IsEnabled, Sink::WriteToFile};

use bbtree::unsync::BBTreeSet;
