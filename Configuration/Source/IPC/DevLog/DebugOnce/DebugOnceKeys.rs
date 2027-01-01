/// Lazily initialise and borrow the emitted-key set.
pub(in crate::IPC::DevLog::Support::DebugOnce) fn Fn()

-> &'static Mutex<BBTreeSet<String>> {

	DebugOnceCache.get_or_init(|| Mutex::new(BBTreeSet::new()))
}

use std::sync::{Mutex, OnceLock};

use crate::IPC::DevLog::{
	DebugOnce::DebugOnceCache::Static as DebugOnceCache,
	IsEnabled,
	Sink::WriteToFile,
};

use bbtree::unsync::BBTreeSet;
