//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::NormalizeServiceType: type normalisation
//!
//! ## Contract
//!
//! - `Fn(Value) -> Result<String, String>`: normalises `service_type` (variant
//!   name string or numeric tag `0`/`1`/`2`/`99`).
//!
//! ## Limits
//!
//! - Unknown strings/numbers and non-string/non-number values are refused.

/// Normalises `service_type` (variant name string or numeric tag).
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Value:Option<&Value>,
) -> Result<String, String> {

	match Value {
		None | Some(Value::Null) => Ok("ExtensionHost".to_string()),

		Some(Value::String(Text)) => {
			match Text.as_str() {
				"ExtensionHost" | "Configuration" | "Logging" | "Custom" => {
					Ok(Text.clone())
				},

				Other => Err(format!("unknown service_type: {}", Other)),
			}
		},

		Some(Value::Number(Number)) => {
			match Number.as_u64() {
				Some(0) => Ok("ExtensionHost".to_string()),

				Some(1) => Ok("Configuration".to_string()),

				Some(2) => Ok("Logging".to_string()),

				Some(99) => Ok("Custom".to_string()),

				_ => Err(format!("unknown service_type: {}", Number)),
			}
		},

		_ => {
			Err("registration.service_type must be a string or number"
				.to_string())
		},
	}
}

use serde_json::Value;
