//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::PayloadText::Fn: PayloadText
//!

use serde_json::Value;

/// Reads a text payload field from either an object payload or a positional
/// argument.
pub(super) fn Fn(Arguments:&[Value], Name:&str, Position:usize) -> String {
	match super::PayloadValue::Fn(Arguments, Name, Position) {
		Some(Value::String(Text)) => Text,

		Some(Value::Object(Map)) => {
			Map.get("value").and_then(Value::as_str).unwrap_or("").to_string()
		},

		Some(Value::Number(Number)) => Number.to_string(),

		_ => String::new(),
	}
}
