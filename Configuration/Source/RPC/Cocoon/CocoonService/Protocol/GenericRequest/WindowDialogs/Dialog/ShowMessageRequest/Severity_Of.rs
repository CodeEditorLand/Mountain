//! # WindowDialogs::Dialog::ShowMessageRequest::Severity_Of: severity decoder

/// Decode the severity from an object field or positional index.
pub(super) fn Fn(Params:&Value) -> Severity::Enum {

	match super::super::super::super::Parameters::At::Fn(Params, "severity", 0)

	{
		Some(Value::Number(Number)) => {
			match Number.as_i64() {
				Some(2) => Severity::Enum::Warning,

				Some(3) => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		Some(Value::String(Text)) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::Enum::Warning,

				"error" => Severity::Enum::Error,

				_ => Severity::Enum::Info,
			}
		},

		_ => Severity::Enum::Info,
	}
}

use serde_json::Value;

use Common::UserInterface::DTO::Severity;
