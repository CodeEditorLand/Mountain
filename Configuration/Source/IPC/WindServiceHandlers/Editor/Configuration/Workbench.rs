//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Workbench: workbench configuration handler
//!
//! ## Contract
//!
//! - `Fn(RunTime, _Arguments) -> Result<Value, String>`: asks the
//!   `VSCodeAPI/workspace/getConfiguration` tile for the whole-configuration
//!   instruction (`Resolve("[]")` -> `key: null`) and returns the merged
//!   workbench configuration from the configuration provider with default
//!   overrides.
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a malformed, empty or boundary-rejected
//!   instruction becomes `null` (explicit typed default policy), preserving the
//!   previous `unwrap_or(Value::Null)` fallback.
//! - `MUST` ignore `_Arguments`.
//! - Refuses provider failures with `"Failed to get workbench configuration:
//!   ..."` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not validate or use arguments and does not mutate configuration.

/// Returns the merged workbench configuration with default overrides.
///
/// # Errors
///
/// Returns an error string when the configuration provider fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	_Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::workspace::getConfiguration::Contract::SURFACE::Const,
		"[]",
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Limit = Hosted::Boundary::Limit::Default();

	let Parsed: Value = Hosted::Boundary::Decode::Fn(&Instruction, &Limit)
		.unwrap_or(Value::Null);

	let Key: Option<String> = match Parsed.get("key") {
		Some(Value::String(Text)) => Some(Text.clone()),

		_ => None,
	};

	let provider: Arc<dyn Configuration::Provider::ConfigurationProvider> =
		RunTime.Environment.Require();

	dev_log!("config", "workbench config retrieved");

	use Common::{
		Configuration,
		Configuration::{
			DTO::Overrides::DTOOverrides,
			Provider::ConfigurationProvider as _,
		},
		Environment::Requires::EnvironmentRequires as _,
	};

	Ok(provider
		.GetConfigurationValue(Key, Overrides::DTOOverrides::default())
		.await
		.map_err(|Error| {
			format!("Failed to get workbench configuration: {}", Error)
		})?)
}

use std::sync::Arc;

use Common::Configuration::DTO::Overrides;
use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
