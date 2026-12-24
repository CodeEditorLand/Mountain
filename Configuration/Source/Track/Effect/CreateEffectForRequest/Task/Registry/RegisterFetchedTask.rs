//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry::RegisterFetchedTask: fetched task registrar
//!
//! ## Contract
//!
//! - `Fn(&RunTime, &Value) -> Value`: assigns a stable id to one fetched task
//!   and stores its definition.
//!
//! ## Limits
//!
//! - Non-object values pass through unchanged.

/// Assigns a stable id to one fetched task and stores its definition.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Task:&Value,
) -> Value {
	let mut Stored = Task.clone();

	if !Stored.is_object() {
		return Stored;
	}

	let _ = super::EnsureTaskID::Fn(RunTime, &mut Stored);

	Stored
}

use serde_json::Value;
