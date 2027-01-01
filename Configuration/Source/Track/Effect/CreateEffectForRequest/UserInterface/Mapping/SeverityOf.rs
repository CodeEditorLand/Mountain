//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Mapping::SeverityOf: severity value mapper
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Severity::DTOSeverityEnum`: maps a severity string or numeric enum to
//!   the provider's severity (`2`/`warning`/`warn` to Warning, `3`/`error` to
//!   Error, everything else to Info).
//!
//! ## Limits
//!
//! - Unknown values default to Info.

/// Maps a severity string or numeric enum to the provider's severity.
pub(crate) fn Fn(Value_:&Value) -> Severity::DTOSeverityEnum {

	match Value_ {
		Value::Number(Number) => {
			match Number.as_u64() {
				Some(2) => Severity::DTOSeverityEnum::Warning,

				Some(3) => Severity::DTOSeverityEnum::Error,

				_ => Severity::DTOSeverityEnum::Info,
			}
		},

		Value::String(Text) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::DTOSeverityEnum::Warning,

				"error" => Severity::DTOSeverityEnum::Error,

				_ => Severity::DTOSeverityEnum::Info,
			}
		},

		_ => Severity::DTOSeverityEnum::Info,
	}
}

use Common::UserInterface::DTO::Severity;

use serde_json::Value;
