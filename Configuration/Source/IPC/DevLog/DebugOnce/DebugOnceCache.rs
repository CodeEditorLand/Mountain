//! # LibraryMountain::IPC::DevLog::DebugOnce::DebugOnceCache: process-wide set of keys already emitted

/// Process-wide set of keys already emitted.
pub(in crate::IPC::DevLog::Support::DebugOnce) static Static: OnceLock<
	Mutex<BBTreeSet<String>>,
> = OnceLock::new();

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeSet;

use crate::IPC::DevLog::{IsEnabled, Sink::WriteToFile};
