//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::HandleOf: handle coercion
//!
//! ## Contract
//!
//! - `Fn(Value) -> Option<u32>`: reads a numeric handle from a number (bounded
//!   to `u32`), a numeric string or a `{ handle }` wrapper.
//!
//! ## Limits
//!
//! - Does not parse handles from arrays; callers unwrap the payload first.

/// Reads a numeric handle from a number, numeric string or `{ handle }` wrapper.
pub(super) fn Fn(Value:&Value) -> Option<u32> {
	match Value {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Raw| {
				(Raw <= u64::from(u32::MAX)).then_some(Raw as u32)
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		Value::Object(Map) => {
			Map.get("handle").and_then(Fn)
		},

		_ => None,
	}
}

use serde_json::Value;
