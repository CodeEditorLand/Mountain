//! # LibraryMountain::IPC::WindServiceHandlers::Configuration::Update: config write
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: writes the value in slot 1 for the key in slot 0
//!   to `Target::Enum::User` through the runtime's configuration provider,
//!   notifies Cocoon `configuration.change` with `{ "keys": [key] }`, and
//!   returns `Value::Null`.
//! - Refuses a missing key with `"Missing configuration key"`, a non-string key
//!   with `"Configuration key must be a string"`, a missing value with
//!   `"Missing configuration value"`, and provider failures with `"Failed to
//!   update configuration: <error>"` (mechanism: `Result` / `ok_or` /
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not surface Cocoon notification failures; the send is
//!   fire-and-forget.
//! - Does not apply non-default overrides or wait for extensions to react.

use std::sync::Arc;

use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Writes one user configuration value and notifies Cocoon of the change.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or not a string, slot 1 is
/// missing, or the provider rejects the write.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	use Common::{
		Configuration,
		Configuration::{
			DTO::{Overrides, Target},
			Provider::Trait as _,
		},
		Environment::Requires::Trait as _,
	};

	let key = Arguments
		.get(0)
		.ok_or("Missing configuration key".to_string())?
		.as_str()
		.ok_or("Configuration key must be a string".to_string())?;

	let value = Arguments
		.get(1)
		.ok_or("Missing configuration value".to_string())?
		.clone();

	{
		let Eliminated:Arc<dyn Configuration::Provider::Trait> =
			RunTime.Environment.Require();

		Eliminated
	}
	.UpdateConfigurationValue(
		key.to_string(),

		value,

		Target::Enum::User,

		Overrides::Struct::default(),

		None,
	)
	.await
	.map_err(|Error| format!("Failed to update configuration: {}", Error))?;

	dev_log!("config", "updated: {}", key);

	// Notify Cocoon so `vscode.workspace.onDidChangeConfiguration` fires
	// for extensions that react to config changes (rust-analyzer, ESLint,
	// Prettier, etc.). Send `keys: [key]` - the shape Configuration.ts
	// expects to invalidate the affected cache entries. Fire-and-forget.
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"configuration.change".to_string(),

		serde_json::json!({ "keys": [key] }),
	)
	.await;

	Store::Discard::Ack(Store::Discard::Reason::New("Configuration:Update"))
}
