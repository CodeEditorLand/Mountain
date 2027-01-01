//! # WindowDialogs::Dialog::ShowMessageRequest::Severity_Of: severity decoder

/// Decode the severity from an object field or positional index.
pub(super) fn Fn(Params:&Value) -> Severity::DTOSeverityEnum {

	match super::super::super::super::Parameters::At::Fn(Params, "severity", 0)

	{
		Some(Value::Number(Number)) => {
			match Number.as_i64() {
				Some(2) => Severity::DTOSeverityEnum::Warning,

				Some(3) => Severity::DTOSeverityEnum::Error,

				_ => Severity::DTOSeverityEnum::Info,
			}
		},

		Some(Value::String(Text)) => {
			match Text.as_str() {
				"warning" | "warn" => Severity::DTOSeverityEnum::Warning,

				"error" => Severity::DTOSeverityEnum::Error,

				_ => Severity::DTOSeverityEnum::Info,
			}
		},

		_ => Severity::DTOSeverityEnum::Info,
	}
}

use serde_json::Value;

use Common::UserInterface::DTO::Severity;
