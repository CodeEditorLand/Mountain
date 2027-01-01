//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue: config writes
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
//!   `MainThread::Families::MainThreadServices::SendInlineCompletionsUnificationState::Fn` with
//!   `extensionUnification` set to the written boolean (the other flags stay
//!   `false` and `expAssignments` is empty; Mountain has no experiment
//!   assignment service). A `terminal.integrated.*` update additionally calls
//!   `TerminalProvider::Profiles::Launch::SendDefaultProfileChanged::Fn`: when the resolved default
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

/// EmitSkyConfigurationChanged.
pub mod EmitSkyConfigurationChanged;

/// CaptureSavedConfiguration.
pub mod CaptureSavedConfiguration;

/// NotifySavedConfiguration.
pub mod NotifySavedConfiguration;

/// PublishConfigurationChange.
pub mod PublishConfigurationChange;

/// PendingFdConfigurationSave.
pub mod PendingFdConfigurationSave;

/// UpdateMemoryConfiguration.
pub mod UpdateMemoryConfiguration;

/// UpdateConfigurationValue.
pub mod UpdateConfigurationValue;

use std::{path::PathBuf, sync::Arc};

use Common::{
	Configuration::DTO::{Overrides, Target},
	Effect::RunTime::EffectRunTime as _,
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
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
