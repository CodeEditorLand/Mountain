//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::GetTaskExecution: task execution resolver
//!
//! ## Contract
//!
//! - `Fn(&RunTime, Value) -> Option<Value>`: resolves a task handle or DTO to
//!   `{ id, task }`, storing the definition.
//!
//! ## Limits
//!
//! - Returns `None` when the handle cannot be resolved to a stored definition.

/// Resolves a task handle or DTO to `{ id, task }`, storing the definition.
pub fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Raw:Value,
) -> Option<Value> {
	let mut TaskValue =
		super::super::Registry::ResolveTaskDTO::Fn(RunTime, &Raw)?;

	Some(json!({
		"id": super::TaskEventID::Fn(super::super::Registry::EnsureTaskID::Fn(RunTime, &mut TaskValue)),
		"task": TaskValue,
	}))
}

use serde_json::{Value, json};
