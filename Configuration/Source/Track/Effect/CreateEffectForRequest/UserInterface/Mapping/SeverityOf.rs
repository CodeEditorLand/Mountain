//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Mapping::SeverityOf: severity value mapper
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Severity::Enum`: maps a severity string or numeric enum to
//!   the provider's severity (`2`/`warning`/`warn` to Warning, `3`/`error` to
//!   Error, everything else to Info).
//!
//! ## Limits
//!
//! - Unknown values default to Info.

/// Maps a severity string or numeric enum to the provider's severity.
pub(crate) fn Fn(Value_:&Value) -> Severity::Enum {

	match Value_ {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(2) => Severity::Enum::Warning,

				Some(3) => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		Value::String(Text) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::Enum::Warning,

				"error" => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		_ => Severity::Enum::Info,
	}
}

use Common::UserInterface::DTO::Severity;

use serde_json::Value;
