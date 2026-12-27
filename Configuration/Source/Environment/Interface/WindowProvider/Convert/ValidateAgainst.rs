//! # LibraryMountain::Environment::Interface::WindowProvider::Convert::ValidateAgainst: fn

/// Evaluates a session validation rule against `Input`.
///
/// The failure message is borrowed until a rule actually fails, and compiled
/// `pattern` regexes are cached by pattern text, so the common valid-input
/// keystroke allocates nothing and compiles nothing.
pub(crate) fn Fn(Validator:&Value, Input:&str) -> Option<(String, u8)> {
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
		if !CompiledPattern(Pattern)
			.map(|Compiled| Compiled.is_match(Input))
			.unwrap_or(false)
		{
			return Some((Message.to_string(), Severity));
		}
	}

	None
}

/// Compiled validator patterns, keyed by the validator's `pattern` text.
///
/// Quick-input validators run on every keystroke; recompiling the same regex
/// on each call costs far more than the match. The cache is bounded and
/// cleared when full, and stores `None` for an invalid pattern so a bad regex
/// is not recompiled per keystroke either.
fn CompiledPattern(Pattern:&str) -> Option<regex::Regex> {
	static Cache:LazyLock<Mutex<HashMap<String, Option<regex::Regex>>>> =
		LazyLock::new(|| Mutex::new(HashMap::new()));

	if let Ok(Cache_) = Cache.lock() {
		if let Some(Compiled) = Cache_.get(Pattern) {
			return Compiled.clone();
		}
	}

	let Compiled = regex::Regex::new(Pattern).ok();

	if let Ok(mut Cache_) = Cache.lock() {
		if Cache_.len() >= 128 {
			Cache_.clear();
		}

		Cache_.insert(Pattern.to_string(), Compiled.clone());
	}

	Compiled
}

use std::{
	collections::{BTreeMap, HashMap},
	sync::{LazyLock, Mutex},
};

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

use super::super::super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
