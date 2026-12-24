//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::TaskEventID: stable task lifecycle event id
//!
//! ## Contract
//!
//! - `Fn(u64) -> String`: returns the stable string id (`task-<n>`) used in
//!   task lifecycle events.
//!
//! ## Limits
//!
//! - Formats only; does not allocate or register a task id.

/// Returns the stable string id used in task lifecycle events.
pub fn Fn(ID:u64) -> String { format!("task-{}", ID) }
