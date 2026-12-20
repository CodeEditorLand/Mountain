//! # Mountain::Environment::ConfigurationProvider::InspectValue: inspection
//!
//! ## Contract
//!
//! - `InspectConfigurationValue(<Environment>, <Key>, <Overrides>) ->
//!   Result<Option<InspectResult::Struct>, Error_Common::Enum>`: re-reads
//!   extension defaults, user `settings.json` and workspace `settings.json`
//!   individually, walks dot-notation keys and resolves `EffectiveValue` as
//!   Workspace -> User -> Default.
//! - `MUST` return `None` when the key is absent from every scope.
//! - Layer load errors propagate as `Error_Common::Enum` (mechanism: `?`).
//!
//! ## Limits
//!
//! - Ignores the `Overrides` argument; language-scoped overrides are not
//!   consulted.
//! - The underlying layer loaders currently always return `Ok`, so inspection
//!   itself never returns `Err`.

use Common::{
	Configuration::DTO::{InspectResult, Overrides},
	Error::Common as Error_Common,
};

use serde_json::Value;

use tauri::Manager;

use crate::{Environment::Utility, dev_log};

/// Inspects a configuration key to get its value from all relevant scopes.
///
/// # Errors
///
/// Returns `Err` when a configuration layer fails to load.
pub(super) async fn InspectConfigurationValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:String,

	_overrides:Overrides::Struct,
) -> Result<Option<InspectResult::Struct>, Error_Common::Enum> {

	dev_log!("config", "[ConfigurationProvider] Inspecting key: {}", key);

	let user_settings_path = Environment
		.ApplicationHandle
		.path()
		.app_config_dir()
		.map(|p| p.join("settings.json"))
		.ok();

	let workspace_settings_path = Environment
		.ApplicationState
		.Workspace
		.WorkSpaceConfigurationPath
		.lock()
		.clone();

	// Read each configuration layer individually.
	let default_config = super::Loading::CollectDefaultConfigurations(
		&Environment.ApplicationState,
	)?;

	let user_config = super::Loading::ReadAndParseConfigurationFile(
		Environment,

		&user_settings_path,
	)
	.await?;

	let workspace_config = super::Loading::ReadAndParseConfigurationFile(
		Environment,

		&workspace_settings_path,
	)
	.await?;

	let get_value_from_dot_path = |node:&Value, path:&str| -> Option<Value> {
		path.split('.').try_fold(node, |n, k| n.get(k)).cloned()
	};

	let mut result_dto = InspectResult::Struct::default();

	result_dto.DefaultValue = get_value_from_dot_path(&default_config, &key);

	result_dto.UserValue = get_value_from_dot_path(&user_config, &key);

	result_dto.WorkSpaceValue =
		get_value_from_dot_path(&workspace_config, &key);

	// Determine the final effective value based on the correct cascade order.
	result_dto.EffectiveValue = result_dto
		.WorkSpaceValue
		.clone()
		.or_else(|| result_dto.UserValue.clone())
		.or_else(|| result_dto.DefaultValue.clone());

	if result_dto.EffectiveValue.is_some() {
		Ok(Some(result_dto))
	} else {
		Ok(None)
	}
}
