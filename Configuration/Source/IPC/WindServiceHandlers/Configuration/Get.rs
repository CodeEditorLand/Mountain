//! # Mountain::IPC::WindServiceHandlers::Configuration::Get: config read
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: reads the configuration key named by the string in
//!   slot 0 through the runtime's `Configuration::Provider::Trait` with
//!   `Overrides::Struct::default()` and returns its JSON value.
//! - Refuses a missing key with `"Missing configuration key"`, a non-string key
//!   with `"Configuration key must be a string"`, and provider failures with
//!   `"Failed to get configuration: <error>"` (mechanism: `Result` / `ok_or` /
//!   `Context`).
//!
//! ## Limits
//!
//! - Does not inspect or merge per-scope overrides beyond the provider's
//!   default overrides.
//! - Does not cache values.

use std::sync::Arc;

use Common::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Reads one configuration value and returns it as JSON.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or not a string, or when the
/// provider cannot read the key.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use Common::{
		Configuration,
		Configuration::{DTO::Overrides::Struct, Provider::Trait as _},
		Environment::Requires::Trait as _,
	};

	let key = Arguments
		.get(0)
		.ok_or("Missing configuration key".to_string())?
		.as_str()
		.ok_or("Configuration key must be a string".to_string())?;

	let provider:Arc<dyn Configuration::Provider::Trait> =
		RunTime.Environment.Require();

	let value = M!(provider
		.GetConfigurationValue(
			Some(key.to_string()),

			Overrides::Struct::default(),
		)
		.await
		|> Context("Failed to get configuration"))?;

	dev_log!("config", "get: {} = {:?}", key, value);

	Ok(value)
}
