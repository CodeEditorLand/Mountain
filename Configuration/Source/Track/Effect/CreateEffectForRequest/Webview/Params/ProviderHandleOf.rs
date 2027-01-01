//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Params::ProviderHandleOf: provider handle

/// Reads a provider handle from a named `providerHandle`/`handle` field or a
/// scalar first positional argument; `0` asks the provider to mint one.
pub fn Fn(Parameters: &Value) -> u32 {
	let Named = Parameters
		.get("providerHandle")
		.or_else(|| Parameters.get("handle"))
		.or_else(|| Parameters.get("provider_handle"));

	let Raw = match Named {
		Some(Value) => Some(Value),

		None => {
			let Items = match Parameters.get("args") {
				Some(Value::Array(Items)) => Some(Items),

				_ => Parameters.as_array(),
			};

			Items.and_then(|Items| Items.first())
		},
	};

	match Raw {
		Some(Value::Number(Number)) => {
			Number
				.as_u64()
				.filter(|Value| *Value <= u64::from(u32::MAX))
				.map(|Value| Value as u32)
				.unwrap_or(0)
		},

		Some(Value::String(Text)) => Text.parse::<u32>().unwrap_or(0),

		_ => 0,
	}
}

use serde_json::Value;
