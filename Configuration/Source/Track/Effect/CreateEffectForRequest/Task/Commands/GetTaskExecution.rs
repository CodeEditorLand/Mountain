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
#[cfg(not(feature = "ReactorTasks"))]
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

/// Resolves a task handle or DTO to `{ id, task }`, storing the definition.
///
/// # Reactor mode
///
/// Under `ReactorTasks` this is an `async fn`: the stable id assignment awaits
/// typed task reactor commands through `EnsureTaskID`.
#[cfg(feature = "ReactorTasks")]
pub async fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Raw:Value,
) -> Option<Value> {

	let mut TaskValue =
		super::super::Registry::ResolveTaskDTO::Fn(RunTime, &Raw)?;

	let ID =
		super::super::Registry::EnsureTaskID::Fn(RunTime, &mut TaskValue).await;

	Some(json!({
		"id": super::TaskEventID::Fn(ID),
		"task": TaskValue,
	}))
}

use serde_json::{Value, json};
