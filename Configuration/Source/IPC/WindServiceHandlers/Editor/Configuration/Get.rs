//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Configuration::Get: config read
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: delegates the key decision to the
//!   `VSCodeAPI/workspace/getConfiguration` tile
//!   (`VSCodeAPI::workspace::getConfiguration::Resolve(&args_json)`), then
//!   reads the configuration through the runtime's
//!   `Configuration::Provider::Trait` with `Overrides::DTOOverrides::default()`
//!   and returns its JSON value.
//! - An absent or `null` key reads the whole configuration (`Section: None`),
//!   matching the recorded observation `[] -> {}`.
//! - Refuses a non-string key with `"Configuration key must be a string"`,
//!   non-JSON arguments with `Invalid_Args:`, and provider failures with
//!   `"Failed to get configuration: <error>"` (mechanism: `Result` / tile
//!   `Resolve` / `Context`).
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a rejected instruction keeps the existing
//!   `Invalid_Tile_Instruction:<error>` refusal with the boundary error text.
//!
//! ## Limits
//!
//! - Does not inspect or merge per-scope overrides beyond the provider's
//!   default overrides.
//! - Does not cache values.
//! - The tile owns the instruction shape; this module owns the provider call.

/// Reads one configuration value and returns it as JSON.
///
/// # Errors
///
/// Returns an error when the tile refuses the arguments (`Invalid_Args:`,
/// `Configuration key must be a string`) or when the provider cannot read the
/// key.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Args_JSON =
		serde_json::to_string(&Arguments).unwrap_or_else(|_| "[]".to_string());

	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::workspace::getConfiguration::Contract::SURFACE::Const,
		&Args_JSON,
	)?;

	let Limit = Hosted::Boundary::Limit::Default();

	let Parsed: Value = Hosted::Boundary::Decode::Fn(&Instruction, &Limit)
		.map_err(|Error| format!("Invalid_Tile_Instruction:{}", Error))?;

	let Key: Option<String> = match Parsed.get("key") {
		Some(Value::String(Text)) => Some(Text.clone()),

		_ => None,
	};

	let provider: Arc<dyn Configuration::Provider::ConfigurationProvider> =
		RunTime.Environment.Require();

	let value = M!(provider
		.GetConfigurationValue(Key.clone(), DTOOverrides::default())
		.await
		|> Context("Failed to get configuration"))?;

	dev_log!("config", "get: {:?} = {:?}", Key, value);

	use Common::{
		Configuration,
		Configuration::{
			DTO::Overrides::DTOOverrides,
			Provider::ConfigurationProvider as _,
		},
		Environment::Requires::EnvironmentRequires as _,
	};

	Ok(value)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
