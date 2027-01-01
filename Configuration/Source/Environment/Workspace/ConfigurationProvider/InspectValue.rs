//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::InspectValue: inspection
//!
//! ## Contract
//!
//! - `InspectConfigurationValue(<Environment>, <Key>, <Overrides>) ->
//!   Result<Option<InspectResult::DTOInspectResult>, Error_Common::Enum>`:
//!   loads the generated defaults, user `settings.json`, workspace
//!   `settings.json`, the workspaceFolder layer selected by
//!   `Overrides.Resource` and the in-memory `Memory` layer into
//!   `Runtime::Layers`, then delegates to `Runtime::Inspect::Fn` for per-scope
//!   lookup, language override values, `LanguageIdentifiers` and
//!   `EffectiveValue` precedence.
//! - `MUST` return `None` when the key is absent from every scope.
//! - `MUST` populate `WorkSpaceFolderValue` from the containing folder's
//!   `.vscode/settings.json` when the resource is inside an open folder, from
//!   every open folder in index order when no resource is given, and leave it
//!   absent when the resource lies outside every open folder.
//! - `MUST` populate `LanguageIdentifiers` with every language identifier
//!   (splitting multi-identifier `[a][b]` blocks) for which any layer defines a
//!   language-specific value for the key; it is `None` when no such value
//!   exists.
//! - The `Default` layer is the generated `Land.ConfigurationModel/1` default
//!   tree overlaid with the scanned extensions' `contributes.configuration`
//!   defaults (`Runtime::ExtensionDefaults::Fn`), so `Inspect` sees the same
//!   extension-contributed default the startup merge sends.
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
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	key: String,

	overrides: Overrides::DTOOverrides,
) -> Result<Option<InspectResult::DTOInspectResult>, Error_Common::ErrorCommon>
{
	dev_log!("config", "[ConfigurationProvider] Inspecting key: {}", key);

	let user_settings_path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::ResolveConfiguration::Fn(
		&Environment.ApplicationHandle,
	)
	.map(|p| p.join("settings.json"))
	.ok();

	let workspace_settings_path =
		Environment.ApplicationState.Workspace.GetConfigurationPath().clone();

	// Read each configuration layer individually. `Runtime::Inspect` normalizes
	// every layer, so flat dotted keys and nested keys resolve the same.
	let layers = super::Runtime::Layers::Layers {
		Default: super::Runtime::ExtensionDefaults::Fn(Environment)?,

		User: super::Loading::ReadAndParseConfigurationFile(
			Environment,
			&user_settings_path,
		)
		.await?,

		Workspace: super::Loading::ReadAndParseConfigurationFile(
			Environment,
			&workspace_settings_path,
		)
		.await?,

		// WorkspaceFolder layer: the containing folder's
		// `.vscode/settings.json` for a resource, all open folders in index
		// order when no resource is given, and empty when the resource lies
		// outside every open folder.
		WorkspaceFolder: super::Loading::LoadFolderLayerForRead(
			Environment,
			overrides.Resource.as_ref(),
		)
		.await?,

		// In-memory `Memory` target layer (process-local, merged on top of the
		// disk scopes).
		Memory: Environment
			.ApplicationState
			.Configuration
			.GetMemoryConfiguration(),
	};

	Ok(super::Runtime::Inspect::Fn(
		&layers,
		&key,
		overrides.OverrideIdentifier.as_deref(),
	))
}

use Common::{
	Configuration::DTO::{InspectResult, Overrides},
	Error::Common as Error_Common,
};

use crate::dev_log;
