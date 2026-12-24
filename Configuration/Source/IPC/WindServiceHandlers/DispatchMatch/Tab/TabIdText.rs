//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabIdText: read a JSON id into text
//!
use serde_json::Value;

/// Reads a JSON id (string or number) into its string form.
pub(super) fn Fn(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		_ => String::new(),
	}
}
