//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::TaskTypeName: task type reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: reads the task type from a task or handle DTO.
//!
//! ## Limits
//!
//! - Returns an empty string when no type is present.

use serde_json::Value;

/// Reads the task type from a task or handle DTO.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(Task:&Value) -> String {
	let Inner =
		Task.get("task").filter(|Inner| Inner.is_object()).unwrap_or(Task);

	let Type = Inner
		.get("definition")
		.filter(|Inner| Inner.is_object())
		.and_then(|Definition| Definition.get("type"))
		.or_else(|| Inner.get("type"))
		.and_then(Value::as_str)
		.unwrap_or("");

	Type.to_string()
}
