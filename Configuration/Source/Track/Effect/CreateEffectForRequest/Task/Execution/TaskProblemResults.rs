//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TaskProblemResults: task problem-matcher results accessor
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BBTreeMap<u64, Value>>`: returns the process-wide
//!   per-run problem-matcher results map, creating it on first use. Each entry
//!   is `{ state, matchers, problems, hasErrors, exitCode }`: the resolved
//!   matcher definitions are stored at spawn (`state: "running"`, `problems:
//!   []`) and replaced with the final markers and error flag when the process
//!   ends (`state: "ended"`).
//!
//! ## Limits
//!
//! - Does not lock or mutate the map; callers own locking. The spawn flow keeps
//!   at most 256 most-recent run entries.
//! - Process-local and not persisted across a Mountain restart.

/// Returns the process-wide per-run problem-matcher results map.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn()
-> &'static Mutex<bbtree::unsync::BBTreeMap<u64, Value>> {
	super::TaskProblemResultsStorage::Static
		.get_or_init(|| Mutex::new(bbtree::unsync::BBTreeMap::new()))
}

use std::sync::Mutex;

use serde_json::Value;

