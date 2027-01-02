//! # LibraryMountain::Environment::Interface::WindowProvider::Convert::ValidateAgainst: evaluates a session validation rule against `Input`

/// Evaluates a session validation rule against `Input`.
///
/// The failure message is borrowed until a rule actually fails, and compiled
/// `pattern` regexes come from the shared bounded `Hosted::Regex::Cache`, so
/// the common valid-input keystroke compiles nothing.
pub(crate) fn Fn(Validator: &Value, Input: &str) -> Option<(String, u8)> {
	let Object = Validator.as_object()?;

	let Message = Object
		.get("message")
		.and_then(Value::as_str)
		.unwrap_or("Invalid value");

	let Severity =
		Object.get("severity").and_then(Value::as_u64).unwrap_or(3) as u8;

	let Length = Input.chars().count() as u64;

	if let Some(Minimum) = Object.get("minLength").and_then(Value::as_u64) {
		if Length < Minimum {
			return Some((Message.to_string(), Severity));
		}
	}

	if let Some(Maximum) = Object.get("maxLength").and_then(Value::as_u64) {
		if Length > Maximum {
			return Some((Message.to_string(), Severity));
		}
	}

	if Object.get("required").and_then(Value::as_bool).unwrap_or(false)
		&& Input.trim().is_empty()
	{
		return Some((Message.to_string(), Severity));
	}

	if let Some(Pattern) = Object.get("pattern").and_then(Value::as_str) {
		if !Hosted::Regex::Cache::Fn(Pattern)
			.map(|Compiled| Compiled.is_match(Input))
			.unwrap_or(false)
		{
			return Some((Message.to_string(), Severity));
		}
	}

	None
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
