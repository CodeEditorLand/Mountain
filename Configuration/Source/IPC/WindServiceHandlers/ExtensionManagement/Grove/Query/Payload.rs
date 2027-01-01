//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::Payload: argument payload
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Option<Value>`: extracts the JSON payload from
//!   `Arguments[0]` (object/array or JSON string).
//!
//! ## Limits
//!
//! - Returns `None` for a missing or scalar argument.

/// Extracts the JSON payload from `Arguments[0]` (object/array or JSON string).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Arguments: &[Value],
) -> Option<Value> {
	match Arguments.first()? {
		Value::String(Text) => serde_json::from_str(Text).ok(),

		Other @ (Value::Object(_) | Value::Array(_)) => Some(Other.clone()),

		_ => None,
	}
}

use serde_json::Value;
