//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Create::TerminalCreateArgumentsOf: terminal creation argument extractor
//!
//! ## Contract
//!
//! - `Fn(&Value) -> (Option<String>, Value)`: extracts `(extHostTerminalId,
//!   options)` from a terminal creation payload. Accepts the ext host's
//!   positional `[extHostTerminalId, launchConfig]`, a single options array
//!   `[launchConfig]`, an object carrying `extHostTerminalId` plus
//!   `config`/`launchConfig`, or a bare options object.
//!
//! ## Limits
//!
//! - Does not validate the launch config; the provider owns that.

/// Extracts `(extHostTerminalId, options)` from a terminal creation payload.
///
/// Accepts the ext host's positional `[extHostTerminalId, launchConfig]`, a
/// single options array `[launchConfig]`, an object carrying
/// `extHostTerminalId` plus `config`/`launchConfig`, or a bare options object.
pub(crate) fn Fn(Parameters:&Value) -> (Option<String>, Value) {

	if let Some(Items) = Parameters.as_array() {
		let Second = Items.get(1);

		match (Items.first(), Second) {
			(Some(Value::String(ID)), None) => {
				return (Some(ID.clone()), json!({}));
			},

			(Some(Value::String(ID)), Some(Options)) => {
				return (Some(ID.clone()), Options.clone());
			},

			(Some(Options), _) => {
				return (
					Options
						.get("extHostTerminalId")
						.and_then(Value::as_str)
						.map(str::to_string),

					Options.clone(),
				);
			},

			(None, _) => return (None, json!({})),
		}
	}

	if let Some(Name) = Parameters.as_str() {
		return (None, json!({ "name": Name }));
	}

	let Options = Parameters
		.get("config")
		.or_else(|| Parameters.get("launchConfig"))
		.or_else(|| Parameters.get("options"))
		.cloned()
		.unwrap_or_else(|| Parameters.clone());

	let ExtHostTerminalID = Parameters
		.get("extHostTerminalId")
		.and_then(Value::as_str)
		.or_else(|| Options.get("extHostTerminalId").and_then(Value::as_str))
		.map(str::to_string);

	(ExtHostTerminalID, Options)
}

use serde_json::{Value, json};
