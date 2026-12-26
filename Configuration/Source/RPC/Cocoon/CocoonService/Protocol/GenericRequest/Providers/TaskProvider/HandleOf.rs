//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Providers::TaskProvider::HandleOf: provider handle reader

/// Reads a numeric provider handle from a number, numeric string or
/// `{ handle }` wrapper.
pub(super) fn Fn(Value:Option<&Value>) -> Option<u32> {

	match Value {
		Some(Value::Number(Number)) => {
			Number.as_u64().and_then(|Raw| {
				(Raw <= u64::from(u32::MAX)).then_some(Raw as u32)
			})
		},

		Some(Value::String(Text)) => Text.parse::<u32>().ok(),

		Some(Value::Object(Map)) => {
			Map.get("handle").and_then(|Inner| self::Fn(Some(Inner)))
		},

		_ => None,
	}
}

use serde_json::Value;
