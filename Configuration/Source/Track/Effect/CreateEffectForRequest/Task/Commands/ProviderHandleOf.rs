//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::ProviderHandleOf: task provider handle reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<u32>`: reads an extHost task-provider handle from a
//!   number, numeric string or `{ handle }` wrapper.
//!
//! ## Limits
//!
//! - Rejects values outside the `u32` range or not parseable as a handle.

use serde_json::Value;

/// Reads an extHost task-provider handle from a number, numeric string or
/// `{ handle }` wrapper.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(Value:&Value) -> Option<u32> {
	match Value {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Raw| {
				(Raw <= u64::from(u32::MAX)).then_some(Raw as u32)
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		Value::Object(Map) => {
			Map.get("handle").and_then(|Inner| Fn(Inner))
		},

		_ => None,
	}
}
