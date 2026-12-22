//! # LibraryMountain::Environment::ConfigurationProvider::UpdateValue: config writes
//!
//! ## Contract
//!
//! - `UpdateConfigurationValue(<Environment>, <Key>, <Value>, <Target>,
//!   <Overrides>, <ScopeToLanguage>) -> Result<(), Error_Common::Enum>`:
//!   resolves the target file, read-modify-writes it (supporting `[<lang>]`
//!   blocks; `null` removes a key), clears the parse cache, re-merges, emits
//!   `sky://configuration/changed` and sends Cocoon `configuration.changed`
//!   with the full `IConfigurationInitData` plus `{ keys, overrides }`.
//! - `MUST` map `User`/`UserLocal` to the app-config `settings.json`,
//!   `Workspace` to the workspace settings path, `WorkspaceFolder` to the first
//!   folder's `.vscode/settings.json`, and `Memory` to the in-memory merged
//!   config only.
//! - Refuses `Default`/`Policy` targets (mechanism: `Result` returning
//!   `InvalidArgument`), missing config paths or folders (mechanism: `Result`
//!   returning `ConfigurationLoad`), and write/serialization errors (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Ignores `ScopeToLanguage`.
//! - `WorkspaceFolder` uses the first open workspace folder; per-folder
//!   overrides are not plumbed through.
//! - `Memory` writes live only for the session.
//! - A missing or malformed settings file is treated as an empty object; read
//!   failures are defaulted rather than propagated.

use std::{path::PathBuf, sync::Arc};

use Common::{
	Configuration::DTO::{Overrides, Target},
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::{
		ReadFile::Fn as ReadFile,
		WriteFileBytes::Fn as WriteFileBytes,
	},
	IPC::SkyEvent,
};

use serde_json::{Map, Value, json};

use tauri::Manager;

use crate::{
	Environment::Utility,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Updates a configuration value in the appropriate `settings.json` file.
///
/// `ScopeToLanguage` is currently ignored.
///
/// # Errors
///
/// Returns `Err` for read-only targets, missing config paths, JSON
/// serialization failures or file write failures.
pub(super) async fn UpdateConfigurationValue(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:String,

	value:Value,

	Target:Target::Enum,

	overrides:Overrides::Struct,

	_scope_to_language:Option<bool>,
) -> Result<(), Error_Common::Enum> {

	dev_log!(
		"config",

		"[ConfigurationProvider] Updating key '{}' in target {:?}",

		key,

		Target
	);

	let LanguageOverride = overrides
		.OverrideIdentifier
		.clone()
		.filter(|Identifier| !Identifier.is_empty());

	let runtime = Environment
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone();

	let config_path:PathBuf = match Target {
		// Land treats `UserLocal` and `User` as the same `settings.json`
		// at the app-config dir. Stock VS Code differentiates them when
		// settings sync is on (UserLocal stays per-machine, User syncs);
		// Land has no sync backend, so the distinction is moot.
		Target::Enum::UserLocal | Target::Enum::User => {
			Environment
				.ApplicationHandle
				.path()
				.app_config_dir()
				.map(|p| p.join("settings.json"))
				.map_err(|error| {
					Error_Common::Enum::ConfigurationLoad {
						Description:format!(
							"Could not resolve user config path: {}",

							error
						),
					}
				})?
		},

		Target::Enum::Workspace => {
			Environment
				.ApplicationState
				.Workspace
				.GetConfigurationPath()
				.clone()
				.ok_or_else(|| {
					Error_Common::Enum::ConfigurationLoad {
						Description:"No workspace configuration path set"
							.into(),
					}
				})?
		},

		// `WorkspaceFolder` (multi-root) - write to
		// `<folder>/.vscode/settings.json` of the first workspace
		// folder. Multi-root extensions should pass the folder URI
		// in `_overrides.resource`; until that's plumbed through the
		// trait the first folder is the closest stable approximation.
		Target::Enum::WorkspaceFolder => {
			let FoldersGuard =
				Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

			let First = FoldersGuard.first().ok_or_else(|| {
				Error_Common::Enum::ConfigurationLoad {
					Description:"No workspace folders open for \
					             WorkspaceFolder target"
						.into(),
				}
			})?;

			First
				.URI
				.to_file_path()
				.map_err(|_| {
					Error_Common::Enum::ConfigurationLoad {
						Description:format!(
							"Workspace folder URI is not a local path: {}",

							First.URI
						),
					}
				})?
				.join(".vscode")
				.join("settings.json")
		},

		// `Memory` target only updates the in-memory configuration
		// state for the lifetime of the session - no disk write.
		// `SetGlobalValue` writes into the merged-config DTO; the
		// DTO is the same map `GetValue` reads from, so subsequent
		// `Inspect` / `Get` calls reflect the override immediately.
		Target::Enum::Memory => {
			Environment
				.ApplicationState
				.Configuration
				.SetGlobalValue(&key, value.clone());

			dev_log!(
				"config",

				"[ConfigurationProvider] Memory target: stored in-memory \
				 value for '{}'",
				key
			);

			// The merged map changed even though no file was written: send
			// the full configuration to Cocoon so extensions observe the
			// in-memory override.
			let Overrides = match LanguageOverride {
				Some(Identifier) => json!([[Identifier, [key.clone()]]]),

				None => json!([]),
			};

			crate::ProcessManagement::InitializationData::SendCocoonConfigurationChanged(
				Environment,

				vec![key],

				Overrides,
			)
			.await;

			return Ok(());
		},

		// `Default` and `Policy` are read-only by spec.
		Target::Enum::Default | Target::Enum::Policy => {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"target".into(),
				Reason:format!(
					"Configuration target {:?} is read-only",

					Target
				),
			});
		},
	};

	// Read the file, modify it, and write it back.
	let bytes = M!(runtime.Run(ReadFile(config_path.clone())).await |> Default);

	let mut current_config:Value = serde_json::from_slice(&bytes)
		.unwrap_or_else(|_| Value::Object(Map::new()));

	match current_config {
		Value::Object(ref mut RootMap) => {
			match overrides
				.OverrideIdentifier
				.as_deref()
				.filter(|S| !S.is_empty())

			{
				Some(LangID) => {
					// Language-scoped override: write into `"[<langId>]": {
					// key: value }`. This is how VS Code stores per-language
					// defaults:   `prettier-vscode` sets `"[typescript]": {
					// "editor.defaultFormatter": "..." }`   `vscode-eslint`
					// sets `"[javascript]": { "editor.codeActionsOnSave":
					// {...} }`
					let ScopeKey = format!("[{}]", LangID);

					match RootMap
						.entry(ScopeKey.clone())
						.or_insert_with(|| Value::Object(Map::new()))

					{
						Value::Object(LangMap) => {
							if value.is_null() {
								LangMap.remove(&key);

								if LangMap.is_empty() {
									RootMap.remove(&ScopeKey);
								}

								dev_log!(
									"config",

									"[ConfigurationProvider] Removed '[{}]' \
									 key '{}'",
									LangID,

									key
								);
							} else {
								LangMap.insert(key.clone(), value.clone());

								dev_log!(
									"config",

									"[ConfigurationProvider] Updated '[{}]' \
									 key '{}'",
									LangID,

									key
								);
							}
						},

						_ => {},
					}
				},

				None => {
					// Top-level key - standard behaviour.
					if value.is_null() {
						RootMap.remove(&key);

						dev_log!(
							"config",

							"[ConfigurationProvider] Removed configuration \
							 key '{}'",
							key
						);
					} else {
						RootMap.insert(key.clone(), value.clone());

						dev_log!(
							"config",

							"[ConfigurationProvider] Updated configuration \
							 key '{}'",
							key
						);
					}
				},
			}
		},

		_ => {},
	}

	runtime
		.Run(WriteFileBytes(
			config_path.clone(),

			serde_json::to_vec_pretty(&current_config)?,

			true,

			true,
		))
		.await?;

	// Invalidate the parsed-settings.json cache so the very next
	// Inspect / merge re-reads from disk. Without this, the cached
	// parse from before this update could stick around for up to
	// 250 ms and feed stale values to the workbench until expiry.
	crate::Environment::ConfigurationProvider::Loading::ClearSettingsFileCache(
	);

	// Re-merge all configurations to update the live state.
	crate::Environment::ConfigurationProvider::Loading::Fn(Environment).await?;

	// Notify Sky (the VS Code workbench) so its ConfigurationService rebuilds
	// its cached model. Without this the Settings UI and workspace inspectors
	// don't reflect extension-triggered writes until a window reload.
	let EmitPayload = serde_json::json!({ "keys": [key] });

	match LogSkyEmit(
		&Environment.ApplicationHandle,

		SkyEvent::Enum::ConfigurationChanged.AsStr(),

		EmitPayload,
	) {
		Err(Error) => {
			dev_log!(
				"config",

				"warn: [ConfigurationProvider] sky://configuration/changed \
				 emit failed: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	// Propagate the full merged configuration to Cocoon's vanilla extension
	// host. `configuration.changed` carries the complete
	// `IConfigurationInitData` shape plus the vanilla `IConfigurationChange`
	// (`{ keys, overrides }`) so `ExtHostConfiguration.$acceptConfigurationChanged`
	// rebuilds its provider and fires `onDidChangeConfiguration`. Awaiting
	// keeps ordering: callers that still send the legacy keys-only
	// `configuration.change` after this write land second and Cocoon
	// acknowledges that one without firing a duplicate event.
	let ChangeOverrides = match LanguageOverride {
		Some(Identifier) => json!([[Identifier, [key.clone()]]]),

		None => json!([]),
	};

	crate::ProcessManagement::InitializationData::SendCocoonConfigurationChanged(
		Environment,

		vec![key.clone()],

		ChangeOverrides,
	)
	.await;

	Ok(())
}
