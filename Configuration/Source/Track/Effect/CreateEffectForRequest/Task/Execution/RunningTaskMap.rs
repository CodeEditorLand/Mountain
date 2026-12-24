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
pub(super) fn Fn() -> &'static Mutex<HashMap<u64, u32>> {
	super::RunningTasks::Static.get_or_init(|| Mutex::new(HashMap::new()))
}

use std::collections::HashMap;
use std::sync::Mutex;
