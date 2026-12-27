//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::RunningTaskMap: live spawned-task map accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<HashMap<u64, u32>>`: returns the process-wide
//!   running-task map, creating it on first use.
//!
//! ## Limits
//!
//! - Does not lock or mutate the map; callers own locking.

/// Returns the process-wide running-task map, creating it on first use.
pub(super) fn Fn() -> &'static Mutex<bbtree::unsync::BBTreeMap<u64, u32>> {
	super::RunningTasks::Static.get_or_init(|| {
		Mutex::new(bbtree::unsync::BBTreeMap::new())
	})
}

use std::sync::Mutex;
