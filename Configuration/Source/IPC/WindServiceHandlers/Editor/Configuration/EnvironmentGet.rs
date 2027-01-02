//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet: reads one process environment variable and returns its value as JSON
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: reads the environment variable named by the string
//!   in slot 0 and returns its value as a JSON string.
//! - Refuses a missing key with `"Missing environment key"`, a non-string key
//!   with `"Environment key must be a string"`, and an unset or non-Unicode
//!   variable with `"Failed to get environment variable: <error>"` (mechanism:
//!   `Result` / `ok_or` / `map_err`).
//!
//! ## Limits
//!
//! - Reads the process environment directly; ignores `RunTime`.
//! - Does not expand variables or return a default for unset keys.

/// Reads one process environment variable and returns its value as JSON.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or not a string, or when the
/// variable is unset or not valid Unicode.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let key = Arguments
		.get(0)
		.ok_or("Missing environment key".to_string())?
		.as_str()
		.ok_or("Environment key must be a string".to_string())?;

	dev_log!("config", "env_get: {}", key);

	Ok(json!(Hosted::Environment::Read::String(key).ok_or_else(|| {
		format!(
			"Failed to get environment variable: {}",
			std::env::VarError::NotPresent
		)
	})?))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
