//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::CocoonPayload: relay payload
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Value`: returns `Value::Null` for zero
//!   arguments, the single argument for one, and `Value::Array(Arguments)` for
//!   several.
//! - `MUST` keep the relayed payload shape identical for every forwarded
//!   command.
//!
//! ## Limits
//!
//! - Never returns an error; an empty argument list is `null`.
//!
//! Because: `DispatchMatch` and `Debug` shared an identical private copy, so
//! one owner keeps the relayed payload shape identical.

/// Builds the JSON-RPC payload forwarded to Cocoon from a wire argument list.
pub fn Fn(Arguments:Vec<Value>) -> Value {

	match Arguments.len() {
		0 => Value::Null,

		1 => Arguments.into_iter().next().unwrap_or(Value::Null),

		_ => Value::Array(Arguments),
	}
}

use serde_json::Value;
