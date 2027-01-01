//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Update: config write
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: writes the value in slot 1 for the key in slot 0
//!   to `Target::Enum::User` through the runtime's configuration provider, and
//!   returns `Value::Null`. The provider's update path emits
//!   `sky://configuration/changed` once and sends Cocoon the full
//!   `configuration.changed` snapshot once; this handler does not send a second
//!   legacy `configuration.change`.
//! - Refuses a missing key with `"Missing configuration key"`, a non-string key
//!   with `"Configuration key must be a string"`, a missing value with
//!   `"Missing configuration value"`, and provider failures with `"Failed to
//!   update configuration: <error>"` (mechanism: `Result` / `ok_or` /
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not surface provider notification failures; the provider logs and
//!   swallows them.
//! - Does not apply non-default overrides or wait for extensions to react.

/// Writes one user configuration value and notifies Cocoon of the change.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or not a string, slot 1 is
/// missing, or the provider rejects the write.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let key = Arguments
		.get(0)
		.ok_or("Missing configuration key".to_string())?
		.as_str()
		.ok_or("Configuration key must be a string".to_string())?;

	let value = Arguments
		.get(1)
		.ok_or("Missing configuration value".to_string())?
		.clone();

	M!(({
		let Eliminated:Arc<dyn Configuration::Provider::ConfigurationProvider> =
			RunTime.Environment.Require();

		Eliminated
	}
	.UpdateConfigurationValue(
		key.to_string(),

		value,

		Target::Enum::User,

		Overrides::DTOOverrides::default(),

		None,
	)
	.await) |> Context("Failed to update configuration"))?;

	dev_log!("config", "updated: {}", key);

	use Common::{
		Configuration,
		Configuration::{
			DTO::{Overrides, Target},
			Provider::ConfigurationProvider as _,
		},
		Environment::Requires::EnvironmentRequires as _,
	};

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Configuration:Update",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
