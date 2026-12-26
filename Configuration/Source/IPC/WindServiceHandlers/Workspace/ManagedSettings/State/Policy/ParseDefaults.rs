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
pub(super) fn Fn(Text:&str, Kind:Kind::Enum) -> Option<Value> {

	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	use serde_json::json;

	match Kind {
		Kind::Enum::Boolean => {
			match Trimmed.trim_matches('"') {
				"1" | "true" | "TRUE" | "YES" | "yes" => {
					Some(Value::Bool(true))
				},

				"0" | "false" | "FALSE" | "NO" | "no" => {
					Some(Value::Bool(false))
				},

				_ => None,
			}
		},

		Kind::Enum::Number => {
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

		Kind::Enum::String => {
			Some(Value::String(Trimmed.trim_matches('"').to_string()))
		},
	}
}

use serde_json::Value;

use super::Kind;
