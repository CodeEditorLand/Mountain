//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::ParseDefaults: defaults parser
//!
//! ## Contract
//!
//! - `Fn(Text, Kind::Enum) -> Option<Value>`: parses one `defaults read` value
//!   as the declared kind.
//!
//! ## Limits
//!
//! - macOS only; empty text yields `None`.

/// Parse one `defaults read` value as the declared kind.
#[cfg(target_os = "macos")]
pub(super) fn Fn(Text: &str, Kind: Kind::PolicyKindEnum) -> Option<Value> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	use serde_json::json;

	match Kind {
		Kind::PolicyKindEnum::Boolean => {
			Hosted::Text::Flag::Parse(Trimmed.trim_matches('"'))
				.map(Value::Bool)
		},

		Kind::PolicyKindEnum::Number => {
			match Trimmed.parse::<i64>() {
				Ok(Number) => Some(json!(Number)),

				Err(_) => {
					match Trimmed.parse::<f64>() {
						Ok(Number) => Some(json!(Number)),

						Err(_) => None,
					}
				},
			}
		},

		Kind::PolicyKindEnum::String => {
			Some(Value::String(Trimmed.trim_matches('"').to_string()))
		},
	}
}

use serde_json::Value;

use super::Kind;
