//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::SourceLabel: source label reader
//!
//! ## Contract
//!
//! - `Fn(Option<&Value>) -> String`: reads a source label from a string or `{
//!   label }` object.
//!
//! ## Limits
//!
//! - Missing or unreadable values yield an empty string.

/// Reads a source label from a string or `{ label }` object.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Value:Option<&Value>,
) -> String {

	match Value {
		Some(Value::String(Label)) => Label.clone(),

		Some(Value::Object(Map)) => {
			Map.get("label").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
