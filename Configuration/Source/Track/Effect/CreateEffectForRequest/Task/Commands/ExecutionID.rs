//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::ExecutionID: task run id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<u64>`: reads the run id from a number,
//!   numeric/`task-<n>` string or id-bearing object (`_id`, `id`, `taskId`,
//!   `executionId`, `task`).
//!
//! ## Limits
//!
//! - Returns `None` when no id-bearing field parses; does not resolve a stored
//!   task definition.

use serde_json::Value;

/// Reads the run id from a number, numeric/`task-<n>` string or id-bearing
/// object.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(Value:&Value) -> Option<u64> {
	match Value {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => super::ParseTaskID::Fn(Text),

		Value::Object(Map) => {
			for Key in ["_id", "id", "taskId", "executionId", "task"] {
				if let Some(ID) =
					Map.get(Key).and_then(|Inner| Fn(Inner))
				{
					return Some(ID);
				}
			}

			None
		},

		_ => None,
	}
}
