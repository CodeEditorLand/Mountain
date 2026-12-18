//! # Mountain::IPC::WindServiceHandlers::Utilities::CocoonPayload
//!
//! ## What this is
//!
//! Builds the JSON-RPC payload forwarded to Cocoon from a wire argument list:
//! zero arguments → `null`, one → that value, several → the array.
//!
//! ## Why it exists
//!
//! `DispatchMatch` and `Debug` each carried an identical private
//! `CocoonPayload`; one owner keeps the forward payload shape identical for
//! every relayed command.
//!
//! ## What it refuses
//!
//! - Nothing: an empty argument list is `null`, never an error.

use serde_json::Value;

pub fn Fn(Arguments:Vec<Value>) -> Value {
	match Arguments.len() {
		0 => Value::Null,

		1 => Arguments.into_iter().next().unwrap_or(Value::Null),

		_ => Value::Array(Arguments),
	}
}
