//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::InspectValue: inspection
//!
//! ## Contract
//!
//! - `InspectConfigurationValue(<Environment>, <Key>, <Overrides>) ->
//!   Result<Option<InspectResult::Struct>, Error_Common::Enum>`: re-reads
//!   extension defaults, user `settings.json`, workspace `settings.json`, the
//!   workspaceFolder layer selected by `Overrides.Resource` and the in-memory
//!   `Memory` layer individually (each normalized so flat dotted keys and
//!   nested keys resolve the same), walks dot-notation keys, resolves
//!   `[<language>]` and multi-identifier `[a][b]` block values when
//!   `Overrides.OverrideIdentifier` is set, fills `MemoryValue`/
//!   `MemoryLanguageValue` from the memory layer, and resolves `EffectiveValue`
//!   as language-scoped memory > folder > workspace > user > default, then base
//!   memory > folder > workspace > user > default.
//! - `MUST` return `None` when the key is absent from every scope.
//! - `MUST` populate `WorkSpaceFolderValue` from the containing folder's
//!   `.vscode/settings.json` when the resource is inside an open folder, from
//!   every open folder in index order when no resource is given, and leave it
//!   absent when the resource lies outside every open folder.
//! - `MUST` populate `LanguageIdentifiers` with every language identifier
//!   (splitting multi-identifier `[a][b]` blocks) for which any layer defines a
//!   language-specific value for the key; it is `None` when no such value
//!   exists.
//! - Layer load errors propagate as `Error_Common::Enum` (mechanism: `?`).
//!
//! ## Limits
//!
//! - Land has no policy layer, so `PolicyValue` and `PolicyLanguageValue` stay
//!   `None`.
//! - `UserLocalValue`/`UserRemoteValue` and their language variants stay
//!   `None`; `UserLocal` shares the user settings file and there is no remote
//!   user settings store.
//! - The underlying layer loaders currently always return `Ok`, so inspection
//!   itself never returns `Err`.

/// Inspects a configuration key to get its value from all relevant scopes.
///
/// # Errors
///
/// Returns `Err` when a configuration layer fails to load.
pub(crate) async fn InspectConfigurationValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:String,

	overrides:Overrides::Struct,
) -> Result<Option<InspectResult::Struct>, Error_Common::Enum> {
	dev_log!("config", "[ConfigurationProvider] Inspecting key: {}", key);

	let user_settings_path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
		.map(|p| p.join("settings.json"))
		.ok();

	let workspace_settings_path =
		Environment.ApplicationState.Workspace.GetConfigurationPath().clone();

	// Read each configuration layer individually.
	// `ReadAndParseConfigurationFile` normalizes dotted keys into the nested
	// tree so inspection and `GetConfigurationValue` resolve the same key
	// shape.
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

	// WorkspaceFolder layer: the containing folder's `.vscode/settings.json`
	// for a resource, all open folders in index order when no resource is
	// given, and empty when the resource lies outside every open folder.
	let folder_config = super::Loading::LoadFolderLayerForRead(
		Environment,
		overrides.Resource.as_ref(),
	)
	.await?;

	// In-memory `Memory` target layer (process-local, merged on top of the
	// disk scopes).
	let memory_config = match Environment
		.ApplicationState
		.Configuration
		.GetMemoryConfiguration()
	{
		Value::Object(Object) => {
			Value::Object(super::Loading::NormalizeSettingsTree(&Object))
		},

		Other => Other,
	};

	let get_value_from_dot_path = |node:&Value, path:&str| -> Option<Value> {
		path.split('.').try_fold(node, |n, k| n.get(k)).cloned()
	};

	let mut result_dto = InspectResult::Struct::default();

	result_dto.DefaultValue = get_value_from_dot_path(&default_config, &key);

	result_dto.UserValue = get_value_from_dot_path(&user_config, &key);

	result_dto.WorkSpaceValue =
		get_value_from_dot_path(&workspace_config, &key);

	result_dto.WorkSpaceFolderValue =
		get_value_from_dot_path(&folder_config, &key);

	result_dto.MemoryValue = get_value_from_dot_path(&memory_config, &key);

	if let Some(ref identifier) = overrides
		.OverrideIdentifier
		.clone()
		.filter(|Identifier| !Identifier.is_empty())
	{
		// `LanguageValueFor` handles both `[<lang>]` and multi-identifier
		// `[a][b]` blocks naming the requested identifier.
		result_dto.DefaultLanguageValue =
			super::Loading::LanguageValueFor(&default_config, identifier, &key);

		result_dto.UserLanguageValue =
			super::Loading::LanguageValueFor(&user_config, identifier, &key);

		result_dto.WorkSpaceLanguageValue = super::Loading::LanguageValueFor(
			&workspace_config,
			identifier,
			&key,
		);

		result_dto.WorkSpaceFolderLanguageValue =
			super::Loading::LanguageValueFor(&folder_config, identifier, &key);

		result_dto.MemoryLanguageValue =
			super::Loading::LanguageValueFor(&memory_config, identifier, &key);
	}

	// Every language identifier for which any layer defines a language-specific
	// value for this key, regardless of the requested identifier.
	let mut language_identifiers:Vec<String> = Vec::new();

	for layer in [
		&default_config,
		&user_config,
		&workspace_config,
		&folder_config,
		&memory_config,
	] {
		for identifier in super::Loading::LanguageIdentifiersFor(layer, &key) {
			if !language_identifiers.contains(&identifier) {
				language_identifiers.push(identifier);
			}
		}
	}

	if !language_identifiers.is_empty() {
		result_dto.LanguageIdentifiers = Some(language_identifiers);
	}

	// Effective value: language-scoped memory > folder > workspace > user >
	// default, then base memory > folder > workspace > user > default.
	result_dto.EffectiveValue = result_dto
		.MemoryLanguageValue
		.clone()
		.or_else(|| result_dto.WorkSpaceFolderLanguageValue.clone())
		.or_else(|| result_dto.WorkSpaceLanguageValue.clone())
		.or_else(|| result_dto.UserLanguageValue.clone())
		.or_else(|| result_dto.DefaultLanguageValue.clone())
		.or_else(|| result_dto.MemoryValue.clone())
		.or_else(|| result_dto.WorkSpaceFolderValue.clone())
		.or_else(|| result_dto.WorkSpaceValue.clone())
		.or_else(|| result_dto.UserValue.clone())
		.or_else(|| result_dto.DefaultValue.clone());

	if result_dto.EffectiveValue.is_some() {
		Ok(Some(result_dto))
	} else {
		Ok(None)
	}
}

use Common::{
	Configuration::DTO::{InspectResult, Overrides},
	Error::Common as Error_Common,
};
use serde_json::Value;
use tauri::Manager;

use crate::{Environment::Utility, dev_log};
