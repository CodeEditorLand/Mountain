//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabIdText: read a JSON id into text
//!

/// Reads a JSON id (string or number) into its string form.
pub(super) fn Fn(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		_ => String::new(),
	}
}

use serde_json::Value;
