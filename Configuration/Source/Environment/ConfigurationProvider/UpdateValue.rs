//! # LibraryMountain::Environment::ConfigurationProvider::UpdateValue: config writes
//!
//! ## Contract
//!
//! - `UpdateConfigurationValue(<Environment>, <Key>, <Value>, <Target>,
//!   <Overrides>, <ScopeToLanguage>) -> Result<(), Error_Common::Enum>`:
//!   resolves the target file, normalizes the existing settings file into the
//!   nested configuration tree, read-modify-writes it by dot path (supporting
//!   `[<lang>]` and multi-identifier `[a][b]` blocks; `null` removes a key and
//!   prunes empty parents), clears the parse cache, re-merges, emits
//!   `sky://configuration/changed` once and sends Cocoon
//!   `configuration.changed` once with the full `IConfigurationInitData` plus
//!   `{ keys, overrides }`. A `workbench.colorTheme` update additionally sends
//!   `$acceptSyntaxHighlightingThemeChanged` to Cocoon so the ext host fires
//!   `vscode.languages.onDidChangeSyntaxHighlighting`. A
//!   `chat.extensionUnification.enabled` update additionally sends
//!   `ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState` through
//!   `MainThreadServices::SendInlineCompletionsUnificationState` with
//!   `extensionUnification` set to the written boolean (the other flags stay
//!   `false` and `expAssignments` is empty; Mountain has no experiment
//!   assignment service). A `terminal.integrated.*` update additionally calls
//!   `TerminalProvider::SendDefaultProfileChanged`: when the resolved default
//!   shell path changed, Mountain sends `$acceptDefaultProfile` to Cocoon and
//!   the ext host fires `env.onDidChangeShell`; an unchanged shell sends
//!   nothing.
//! - `MUST` write dotted keys as nested objects so
//!   `GetConfigurationValue("workbench.colorTheme")`, `GetActiveColorTheme`,
//!   `ThemesGetActive`, Wind `configuration:get` and extension
//!   `$getConfiguration` read back the written value.
//! - `MUST` map `User`/`UserLocal` to the app-config `settings.json`,
//!   `Workspace` to the workspace settings path (or, in a single-folder
//!   workspace with no workspace file, that folder's `.vscode/settings.json`),
//!   `WorkspaceFolder` to the `.vscode/settings.json` of the most specific open
//!   folder containing `overrides.resource` (falling back to the first open
//!   folder), and `Memory` to the process-local `MemoryConfiguration` layer
//!   only (also normalized by dot path and language override block), which
//!   `Loading::Fn` merges on top of every disk layer and every later read
//!   reapplies, so a memory override survives a later disk write.
//! - `scopeToLanguage`: `false` drops the language identifier (base write);
//!   `true` always writes the `[<lang>]` block; `None` (undefined) writes the
//!   base key when the target has no existing language override for the key and
//!   otherwise writes the language block.
//! - State machine: `Loaded` (Loading merged defaults + user + workspace, the
//!   single-folder workspace settings file and the persisted memory layer) ->
//!   `Updated` (target file or memory layer mutated) -> `Notified` (one Sky
//!   emit and one Cocoon full-snapshot notification).
//! - Refuses `Default`/`Policy` targets (mechanism: `Result` returning
//!   `InvalidArgument`), missing config paths or folders (mechanism: `Result`
//!   returning `ConfigurationLoad`), and write/serialization errors (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - `WorkspaceFolder` falls back to the first open workspace folder when
//!   `overrides.resource` is absent or does not match any open folder.
//! - `Workspace` refuses with `ConfigurationLoad` when no workspace settings
//!   path is set and the workspace has zero or more than one open folder.
//! - `Memory` writes live only for the session (the layer is not persisted to
//!   disk and is cleared only when the process exits). A `Loading::Fn` failure
//!   after the memory layer is mutated returns before notifying and leaves the
//!   mutated memory layer in place.
//! - Rewrites the target file in nested form (top-level dotted keys become
//!   nested objects); map-valued settings keep their literal keys.
//! - A missing or malformed settings file is treated as an empty object; read
//!   failures are defaulted rather than propagated.
//! - A failed `WriteFileBytes` leaves the previous file, cache and live tree
//!   untouched. If the write succeeds but the following `Loading::Fn` re-merge
//!   fails, the previous file bytes are restored (or the newly created file is
//!   removed when none existed), the parse cache is cleared and the re-merge is
//!   retried before the original error is returned. A notification failure
//!   after a successful re-merge is still not rolled back.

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

/// Emits one `sky://configuration/changed` event for `Key`; failures are
/// logged and swallowed.
fn EmitSkyConfigurationChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,
) {
	let EmitPayload = json!({ "keys": [Key] });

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
}

/// Applies a `Memory` target update and releases the state lock before the
/// async caller re-merges configuration.
fn UpdateMemoryConfiguration(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	key:&str,

	value:&Value,

	scope_to_language:Option<bool>,

	LanguageOverride:&mut Option<String>,
) {
	let mut Guard =
		Environment.ApplicationState.Configuration.MemoryConfiguration.lock();

	let mut Root = match &*Guard {
		Value::Object(Object) => super::Loading::NormalizeSettingsTree(Object),

		_ => Map::new(),
	};

	// `scopeToLanguage: undefined` falls back to the base key when the memory
	// layer has no existing language override for this key.
	if scope_to_language.is_none() {
		if let Some(LangID) = LanguageOverride.as_deref() {
			if !super::Loading::HasLanguageOverride(&Root, LangID, key) {
				*LanguageOverride = None;
			}
		}
	}

	super::Loading::ApplySettingsWrite(
		&mut Root,
		key,
		value.clone(),
		LanguageOverride.as_deref(),
	);

	*Guard = Value::Object(Root);
}

/// Updates a configuration value in the appropriate `settings.json` file.
///
/// `scopeToLanguage: false` drops a language override; `true` writes the
/// language block; `None` (undefined) writes the base key when the target has
/// no existing language override for the key and the language block otherwise.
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

	scope_to_language:Option<bool>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"config",
		"[ConfigurationProvider] Updating key '{}' in target {:?}",
		key,
		Target
	);

	let overrides = if scope_to_language == Some(false) {
		let mut Effective = overrides;

		Effective.OverrideIdentifier = None;

		Effective
	} else {
		overrides
	};

	// Requested language scope after `scopeToLanguage: false` drops it. The
	// `scopeToLanguage: undefined` fallback below may still clear it per
	// target when no language override for this key exists yet.
	let mut LanguageOverride = overrides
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
			let ConfiguredPath = Environment
				.ApplicationState
				.Workspace
				.GetConfigurationPath()
				.clone();

			match ConfiguredPath {
				Some(Path) => Path,

				None => {
					let Folders = Environment
						.ApplicationState
						.Workspace
						.GetWorkSpaceFolders();

					match Folders.as_slice() {
						// Single-folder workspace: `.vscode/settings.json` is
						// the workspace settings file.
						[Single] => {
							super::Loading::FolderSettingsPath(Single)
								.ok_or_else(|| {
									Error_Common::Enum::ConfigurationLoad {
										Description:format!(
											"Workspace folder URI is not a \
											 local path: {}",
											Single.URI
										),
									}
								})?
						},

						_ => {
							return Err(
								Error_Common::Enum::ConfigurationLoad {
									Description:"No workspace configuration \
									             path set"
										.into(),
								},
							);
						},
					}
				},
			}
		},

		// `WorkspaceFolder` (multi-root) - write to
		// `<folder>/.vscode/settings.json`. Pick the open folder that
		// contains `overrides.resource` (scheme + authority + path
		// boundary), falling back to the first folder when the resource is
		// absent or matches none of the open folders.
		Target::Enum::WorkspaceFolder => {
			let Folders =
				Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

			let Selected = super::Loading::FolderContainingResource(
				&Folders,
				overrides.Resource.as_ref(),
			)
			.or_else(|| Folders.first().cloned())
			.ok_or_else(|| {
				Error_Common::Enum::ConfigurationLoad {
					Description:"No workspace folders open for \
					             WorkspaceFolder target"
						.into(),
				}
			})?;

			super::Loading::FolderSettingsPath(&Selected).ok_or_else(|| {
				Error_Common::Enum::ConfigurationLoad {
					Description:format!(
						"Workspace folder URI is not a local path: {}",
						Selected.URI
					),
				}
			})?
		},

		// `Memory` target only updates the persisted in-memory layer for the
		// lifetime of the session - no disk write. The layer is stored
		// separately from the merged tree so `Loading::Fn` (and every later
		// disk write) re-applies it instead of dropping the override.
		Target::Enum::Memory => {
			UpdateMemoryConfiguration(
				Environment,
				&key,
				&value,
				scope_to_language,
				&mut LanguageOverride,
			);

			// Rebuild the merged tree from the disk layers plus the memory
			// layer so the override is visible immediately and survives later
			// re-merges.
			super::Loading::Fn(Environment).await?;

			dev_log!(
				"config",
				"[ConfigurationProvider] Memory target: stored in-memory \
				 value for '{}'",
				key
			);

			EmitSkyConfigurationChanged(Environment, &key);

			// The merged map changed even though no file was written: send
			// the full configuration to Cocoon so extensions observe the
			// in-memory override.
			let Overrides = match LanguageOverride {
				Some(Identifier) => json!([[Identifier, [key.clone()]]]),

				None => json!([]),
			};

			crate::ProcessManagement::InitializationData::SendCocoonConfigurationChanged(
				Environment,

				vec![key.clone()],

				Overrides,
			)
			.await;

			if key == "telemetry.telemetryLevel"
				|| key == "telemetry.enableTelemetry"
			{
				crate::Environment::MountainEnvironment::EnvironmentProvider::SendTelemetryLevelChanged(
					Environment,
				)
				.await;
			}

			if key.starts_with("terminal.integrated.") {
				crate::Environment::TerminalProvider::SendDefaultProfileChanged(
					Environment,
				)
				.await;
			}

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

	// Read the file, normalize it into the nested configuration tree, modify it
	// by dot path, and write it back.
	let OriginalBytes:Option<Vec<u8>> =
		runtime.Run(ReadFile(config_path.clone())).await.ok();

	let bytes = OriginalBytes.clone().unwrap_or_default();

	let Parsed:Value = serde_json::from_slice(&bytes)
		.unwrap_or_else(|_| Value::Object(Map::new()));

	let mut current_config:Value = match Parsed.as_object() {
		Some(Object) => {
			Value::Object(super::Loading::NormalizeSettingsTree(Object))
		},

		None => Parsed,
	};

	// `scopeToLanguage: undefined` falls back to the base key when the target
	// file has no existing language override for this key.
	if scope_to_language.is_none() {
		if let Some(LangID) = LanguageOverride.as_deref() {
			let HasOverride = current_config.as_object().is_some_and(|Root| {
				super::Loading::HasLanguageOverride(Root, LangID, &key)
			});

			if !HasOverride {
				LanguageOverride = None;
			}
		}
	}

	match current_config {
		Value::Object(ref mut RootMap) => {
			match LanguageOverride.as_deref() {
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
								let _ = super::Loading::RemoveDottedValue(
									LangMap, &key,
								);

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
								super::Loading::SetDottedValue(
									LangMap,
									&key,
									value.clone(),
								);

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
					// Base key - written at its dot path so flat and nested
					// settings files normalize to the same nested tree.
					if value.is_null() {
						let _ =
							super::Loading::RemoveDottedValue(RootMap, &key);

						dev_log!(
							"config",
							"[ConfigurationProvider] Removed configuration \
							 key '{}'",
							key
						);
					} else {
						super::Loading::SetDottedValue(
							RootMap,
							&key,
							value.clone(),
						);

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

	// Re-merge all configurations to update the live state. If the re-merge
	// fails, restore the previous file so the failed update does not leave a
	// value on disk that the live tree never accepted.
	if let Err(Error) =
		crate::Environment::ConfigurationProvider::Loading::Fn(Environment)
			.await
	{
		match &OriginalBytes {
			Some(Previous) => {
				let _ = runtime
					.Run(WriteFileBytes(
						config_path.clone(),
						Previous.clone(),
						true,
						true,
					))
					.await;
			},

			None => {
				let _ = tokio::fs::remove_file(&config_path).await;
			},
		}

		crate::Environment::ConfigurationProvider::Loading::ClearSettingsFileCache();

		// Best-effort: bring the live tree back in line with the restored
		// file before surfacing the original failure.
		let _ =
			crate::Environment::ConfigurationProvider::Loading::Fn(Environment)
				.await;

		return Err(Error);
	}

	// Notify Sky (the VS Code workbench) once so its ConfigurationService
	// rebuilds its cached model. Without this the Settings UI and workspace
	// inspectors don't reflect extension-triggered writes until a window
	// reload.
	EmitSkyConfigurationChanged(Environment, &key);

	// Propagate the full merged configuration to Cocoon's vanilla extension
	// host. `configuration.changed` carries the complete
	// `IConfigurationInitData` shape plus the vanilla `IConfigurationChange`
	// (`{ keys, overrides }`) so
	// `ExtHostConfiguration.$acceptConfigurationChanged` rebuilds its provider
	// and fires `onDidChangeConfiguration`. Awaiting keeps ordering: callers
	// that still send the legacy keys-only `configuration.change` after this
	// write land second and Cocoon acknowledges that one; the track sender's
	// full snapshot is de-duplicated by Cocoon's canonical signature so only
	// one `$acceptConfigurationChanged` reaches the ext host.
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

	if key == "telemetry.telemetryLevel" || key == "telemetry.enableTelemetry" {
		crate::Environment::MountainEnvironment::EnvironmentProvider::SendTelemetryLevelChanged(Environment)
			.await;
	}

	if key.starts_with("terminal.integrated.") {
		crate::Environment::TerminalProvider::SendDefaultProfileChanged(
			Environment,
		)
		.await;
	}

	// A color-theme change invalidates syntax highlighting in the ext host.
	// Vanilla's workbench theme service pushes
	// `ExtHostLanguages.$acceptSyntaxHighlightingThemeChanged`; `themes:set`
	// separately sends `$acceptActiveColorTheme` for the active theme kind.
	if key == "workbench.colorTheme" {
		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptSyntaxHighlightingThemeChanged".to_string(),
			json!({}),
		)
		.await
		{
			dev_log!(
				"config",
				"warn: [ConfigurationProvider] \
				 $acceptSyntaxHighlightingThemeChanged notify failed: {:?}",
				Error
			);
		}
	}

	// The ext-host inline-completions unification state reflects the
	// `chat.extensionUnification.enabled` setting (vanilla also consults
	// experiment assignments, which Mountain does not have).
	if key == "chat.extensionUnification.enabled" {
		let Enabled = value.as_bool().unwrap_or(false);

		let UnificationState = json!({
			"codeUnification": false,
			"expAssignments": [],
			"extensionUnification": Enabled,
			"modelUnification": false,
		});

		if let Err(Error) =
			crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadServices::SendInlineCompletionsUnificationState(
				Environment,

				UnificationState,
			)
			.await
		{
			dev_log!(
				"config",

				"warn: [ConfigurationProvider] \
				 acceptInlineCompletionsUnificationState failed: {}",
				Error
			);
		}
	}

	Ok(())
}
