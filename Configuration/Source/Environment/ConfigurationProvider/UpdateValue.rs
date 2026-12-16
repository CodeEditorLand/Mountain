//! Configuration value update and persistence.
//!
//! Implements `UpdateConfigurationValue` for `MountainEnvironment`.
//! Resolves the write target to a concrete `settings.json` path,
//! performs a read-modify-write, then invalidates the parse cache and
//! triggers a full re-merge so subsequent reads reflect the change.
//!
//! ## Target resolution
//!
//! | `Target::Enum` | Write destination |
//! |---|---|
//! | `User` / `UserLocal` | `<app-config>/settings.json` |
//! | `Workspace` | workspace `settings.json` |
//! | `WorkspaceFolder` | `<first-folder>/.vscode/settings.json` |
//! | `Memory` | in-memory merged map only; no disk write |
//! | `Default` / `Policy` | error - read-only by spec |
//!
//! Passing `Value::Null` as the new value removes the key from the
//! target file rather than writing a `null` literal, matching
//! VS Code's "reset to default" behaviour.

use FactoryMacro::T;
use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{
	Configuration::DTO::{Overrides, Target},
	Effect::RunTime::Trait as _,
	Error::Common,
	FileSystem::{
		ReadFile::Fn as ReadFile,
		WriteFileBytes::Fn as WriteFileBytes,
	},
	IPC::SkyEvent,
};
use serde_json::{Map, Value};
use tauri::Manager;

use crate::{
	Environment::Utility,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Updates a configuration value in the appropriate `settings.json` file.
pub(super) async fn update_configuration_value(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:String,

	value:Value,

	target:Target::Enum,

	overrides:Overrides::Struct,

	_scope_to_language:Option<bool>,
) -> Result<(), Common::Enum> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Updating key '{}' in target {:?}",
		key,
		target
	);

	let runtime = environment
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone();

	let config_path:PathBuf = match target {
		// Land treats `UserLocal` and `User` as the same `settings.json`
		// at the app-config dir. Stock VS Code differentiates them when
		// settings sync is on (UserLocal stays per-machine, User syncs);
		// Land has no sync backend, so the distinction is moot.
		Target::Enum::UserLocal | Target::Enum::User => {
			environment
				.ApplicationHandle
				.path()
				.app_config_dir()
				.map(|p| p.join("settings.json"))
				.map_err(|error| {
					Common::Enum::ConfigurationLoad {
						Description:format!(
							"Could not resolve user config path: {}",
							error
						),
					}
				})?
		},

		Target::Enum::Workspace => {
			environment
				.ApplicationState
				.Workspace
				.WorkSpaceConfigurationPath
				.lock()
				.clone()
				.ok_or_else(|| {
					Common::Enum::ConfigurationLoad {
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
				environment.ApplicationState.Workspace.WorkSpaceFolders.lock();

			let First = FoldersGuard.first().ok_or_else(|| {
				Common::Enum::ConfigurationLoad {
					Description:"No workspace folders open for \
					             WorkspaceFolder target"
						.into(),
				}
			})?;

			let FolderPath = First.URI.to_file_path().map_err(|_| {
				Common::Enum::ConfigurationLoad {
					Description:format!(
						"Workspace folder URI is not a local path: {}",
						First.URI
					),
				}
			})?;

			FolderPath.join(".vscode").join("settings.json")
		},

		// `Memory` target only updates the in-memory configuration
		// state for the lifetime of the session - no disk write.
		// `SetGlobalValue` writes into the merged-config DTO; the
		// DTO is the same map `GetValue` reads from, so subsequent
		// `Inspect` / `Get` calls reflect the override immediately.
		Target::Enum::Memory => {
			environment
				.ApplicationState
				.Configuration
				.SetGlobalValue(&key, value.clone());

			dev_log!(
				"config",
				"[ConfigurationProvider] Memory target: stored in-memory \
				 value for '{}'",
				key
			);

			return Ok(());
		},

		// `Default` and `Policy` are read-only by spec.
		Target::Enum::Default | Target::Enum::Policy => {
			return Err(Common::Enum::InvalidArgument {
				ArgumentName:"target".into(),
				Reason:format!(
					"Configuration target {:?} is read-only",
					target
				),
			});
		},
	};

	// Read the file, modify it, and write it back.
	let bytes =
		T!(runtime.Run(ReadFile(config_path.clone())).await |> Default);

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

					let LangScope = RootMap
						.entry(ScopeKey.clone())
						.or_insert_with(|| Value::Object(Map::new()));

					match LangScope {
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

	let content_bytes = serde_json::to_vec_pretty(&current_config)?;

	runtime
		.Run(WriteFileBytes(config_path.clone(), content_bytes, true, true))
		.await?;

	// Invalidate the parsed-settings.json cache so the very next
	// Inspect / merge re-reads from disk. Without this, the cached
	// parse from before this update could stick around for up to
	// 250 ms and feed stale values to the workbench until expiry.
	crate::Environment::ConfigurationProvider::Loading::ClearSettingsFileCache(
	);

	// Re-merge all configurations to update the live state.
	crate::Environment::ConfigurationProvider::Loading::Fn(environment).await?;

	// Notify Sky (the VS Code workbench) so its ConfigurationService rebuilds
	// its cached model. Without this the Settings UI and workspace inspectors
	// don't reflect extension-triggered writes until a window reload.
	let EmitPayload = serde_json::json!({ "keys": [key] });

	match LogSkyEmit(
		&environment.ApplicationHandle,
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

	// Also notify Cocoon's extension host so its ConfigCache invalidates the
	// affected key and re-primes. Without this, extensions calling
	// `workspace.getConfiguration().get(key)` after an update continue reading
	// the stale cached value until the next full re-merge notification.
	// Using fire-and-forget: the write is already durable; a Vine failure here
	// must not roll back the successful disk write.
	let NotifyKey = key.clone();

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"configuration.change".to_string(),
			serde_json::json!({ "keys": [NotifyKey] }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"config",
					"warn: [ConfigurationProvider] configuration.change \
					 Cocoon notify failed: {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(())
}
