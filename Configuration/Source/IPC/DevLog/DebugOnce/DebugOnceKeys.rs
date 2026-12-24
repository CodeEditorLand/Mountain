
use std::{
	collections::HashSet,
	sync::{Mutex, OnceLock},
};


use crate::IPC::DevLog::{IsEnabled, Sink::WriteToFile};

use crate::IPC::DevLog::DebugOnce::DebugOnceCache::Static as DebugOnceCache;


/// Lazily initialise and borrow the emitted-key set.
pub(in crate::IPC::DevLog::Support::DebugOnce) fn Fn() -> &'static Mutex<HashSet<String>> {
	DebugOnceCache.get_or_init(|| Mutex::new(HashSet::new()))
}
