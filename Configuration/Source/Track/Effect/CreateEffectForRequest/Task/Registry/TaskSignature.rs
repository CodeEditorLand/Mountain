//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry::TaskSignature: task DTO signature builder
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: builds a canonical signature for a task DTO,
//!   ignoring its transient ids (`_id`, `id`, `taskId`, `executionId`).
//!
//! ## Limits
//!
//! - Does not validate the DTO; unencodable values fall back through
//!   `CanonicalJSON::Fn`.

/// Builds a canonical signature for a task DTO, ignoring its transient ids.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Task:&Value,
) -> String {

	let mut Copy = Task.clone();

	if let Some(Object) = Copy.as_object_mut() {
		for Key in ["_id", "id", "taskId", "executionId"] {
			Object.remove(Key);
		}
	}

	super::CanonicalJSON::Fn(&Copy)
}

use serde_json::Value;
