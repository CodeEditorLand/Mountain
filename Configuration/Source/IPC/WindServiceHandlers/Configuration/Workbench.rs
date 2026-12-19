//! # Mountain::IPC::WindServiceHandlers::Configuration::Workbench: workbench configuration handler
//!
//! ## Contract
//!
//! - `Fn(RunTime, _Arguments) -> Result<Value, String>`: returns the merged
//!   workbench configuration from the configuration provider with default
//!   overrides.
//! - `MUST` ignore `_Arguments`.
//! - Refuses provider failures with `"Failed to get workbench configuration:
//!   ..."` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not validate or use arguments and does not mutate configuration.

use std::sync::Arc;

use Common::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Returns the merged workbench configuration with default overrides.
///
/// # Errors
///
/// Returns an error string when the configuration provider fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	use Common::{
		Configuration,
		Configuration::{DTO::Overrides::Struct, Provider::Trait as _},
		Environment::Requires::Trait as _,
	};

	let provider:Arc<dyn Configuration::Provider::Trait> =
		RunTime.Environment.Require();

	let config = provider
		.GetConfigurationValue(None, Overrides::Struct::default())
		.await
		.map_err(|Error| {
			format!("Failed to get workbench configuration: {}", Error)
		})?;

	dev_log!("config", "workbench config retrieved");

	Ok(config)
}
