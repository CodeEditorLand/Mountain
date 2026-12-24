//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry::ResolveTaskDTO: stored task definition resolver
//!
//! ## Contract
//!
//! - `Fn(&RunTime, &Value) -> Option<Value>`: resolves a handle DTO to its
//!   stored task definition; full task DTOs pass through.
//!
//! ## Limits
//!
//! - Returns `None` when a handle DTO cannot be resolved to a stored
//!   definition.

use serde_json::{Value, json};

/// Resolves a handle DTO to its stored task definition; full task DTOs pass
/// through.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Raw:&Value,
) -> Option<Value> {
	let State = &RunTime.Environment.ApplicationState.Feature.Tasks;

	let mut Task = Raw.clone();

	if let Some(Inner) = Task.get("task").filter(|Inner| Inner.is_object()) {
		Task = Inner.clone();
	}

	let HasDefinition =
		Task.get("definition").filter(|Inner| Inner.is_object()).is_some();

	let HasExecution = Task.get("execution").is_some()
		|| Task.get("command").is_some()
		|| Task.get("commandLine").is_some();

	if !HasDefinition && !HasExecution {
		let ID = super::super::Commands::ExecutionID::Fn(&Task)?;

		if let Some(Stored) = State.GetTask(ID) {
			return Some(Stored);
		}

		return State.Get(ID).map(|Entry| {
			json!({
				"_id": super::super::Commands::TaskEventID::Fn(ID),
				"definition": Entry
					.get("definition")
					.cloned()
					.unwrap_or_else(|| json!({})),
				"hasDefinedMatchers": false,
				"name": Entry.get("name").cloned().unwrap_or(Value::Null),
				"problemMatchers": [],
				"source": {
					"label": Entry.get("source").cloned().unwrap_or(Value::Null)
				},
			})
		});
	}

	Some(Task)
}
