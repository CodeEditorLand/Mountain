//! # LibraryMountain::Environment::Interface::WindowProvider::Convert::ValidateAgainst: fn

/// Evaluates a session validation rule against `Input`.
pub(crate) fn Fn(Validator:&Value, Input:&str) -> Option<(String, u8)> {
	let Object = Validator.as_object()?;

	let Message = Object
		.get("message")
		.and_then(Value::as_str)
		.unwrap_or("Invalid value")
		.to_string();

	let Severity =
		Object.get("severity").and_then(Value::as_u64).unwrap_or(3) as u8;

	let Length = Input.chars().count() as u64;

	if let Some(Minimum) = Object.get("minLength").and_then(Value::as_u64) {
		if Length < Minimum {
			return Some((Message, Severity));
		}
	}

	if let Some(Maximum) = Object.get("maxLength").and_then(Value::as_u64) {
		if Length > Maximum {
			return Some((Message, Severity));
		}
	}

	if Object.get("required").and_then(Value::as_bool).unwrap_or(false)
		&& Input.trim().is_empty()
	{
		return Some((Message, Severity));
	}

	if let Some(Pattern) = Object.get("pattern").and_then(Value::as_str) {
		let Matched = regex::Regex::new(Pattern)
			.map(|Compiled| Compiled.is_match(Input))
			.unwrap_or(false);

		if !Matched {
			return Some((Message, Severity));
		}
	}

	None
}

use std::collections::BTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use super::super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
