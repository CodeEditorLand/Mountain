//! # Mountain::Environment::ConfigurationProvider::InspectValue
//!
//! ## What this is
//!
//! `InspectConfigurationValue` for `MountainEnvironment`: re-reads each
//! configuration layer individually (extension defaults, user
//! `settings.json`, workspace `settings.json`) so callers see which scope
//! supplies a value; dot-notation keys walk the nested JSON tree and
//! `EffectiveValue` resolves Workspace → User → Default.
//!
//! ## What it refuses
//!
//! - A key absent from every scope: `None`; layer load failures propagate.

use CommonLibrary::{
	Configuration::DTO::{InspectResult, Overrides},
	Error::Common,
};
use serde_json::Value;
use tauri::Manager;

use crate::{Environment::Utility, dev_log};

/// Inspects a configuration key to get its value from all relevant scopes.
pub(super) async fn inspect_configuration_value(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:String,

	_overrides:Overrides::Struct,
) -> Result<Option<InspectResult::Struct>, Common::Enum> {
	dev_log!("config", "[ConfigurationProvider] Inspecting key: {}", key);

	let user_settings_path = environment
		.ApplicationHandle
		.path()
		.app_config_dir()
		.map(|p| p.join("settings.json"))
		.ok();

	let workspace_settings_path = environment
		.ApplicationState
		.Workspace
		.WorkSpaceConfigurationPath
		.lock()
		.clone();

	// Read each configuration layer individually.
	let default_config = super::Loading::collect_default_configurations(
		&environment.ApplicationState,
	)?;

	let user_config = super::Loading::read_and_parse_configuration_file(
		environment,
		&user_settings_path,
	)
	.await?;

	let workspace_config = super::Loading::read_and_parse_configuration_file(
		environment,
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
