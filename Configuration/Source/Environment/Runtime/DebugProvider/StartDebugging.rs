//! # LibraryMountain::Environment::Runtime::DebugProvider::StartDebugging: session start
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <FolderURI>, <Configuration>) -> Result<String,
//!   Error_Common::Enum>`: mints a UUID session id, resolves configuration and
//!   adapter descriptor via Cocoon reverse-RPC using the provider/factory
//!   handles stored by `RegisterDebugConfigurationProvider` /
//!   `RegisterDebugAdapterDescriptorFactory`:
//!   `ExtHostDebugService.$resolveDebugConfiguration(handle, folderUri,
//!   configuration)` (5 s) for each registered provider with a resolve method
//!   (the first non-null result wins),
//!   `ExtHostDebugService.$substituteVariables( folderUri, configuration)` (15
//!   s, best effort), and, when the resolving provider recorded
//!   `HasResolve2Method`,
//!   `ExtHostDebugService.$resolveDebugConfigurationWithSubstitutedVariables(
//!   handle, folderUri, configuration)` (5 s); then
//!   `ExtHostDebugService.$provideDebugAdapter(factoryHandle, sessionDTO)` (5
//!   s). The session DTO carries `{ id, type, name, folderUri, configuration }`
//!   so the ext host can revive the workspace folder. If a provider rewrites
//!   `type`, the factory lookup, session DTO type and `DebugState` session
//!   entry all use the resolved type. Spawns or connects by descriptor type
//!   (`executable`, `server`, `pipeServer`, `implementation`), registers the
//!   session in `DebugState`, notifies Cocoon
//!   `ExtHostDebugService.$acceptDebugSessionStarted(sessionDTO)` and emits
//!   `sky://debug/sessionStart`. For an `implementation` descriptor it also
//!   starts the ext-host adapter with
//!   `ExtHostDebugService.$startDASession(handle, sessionDTO)` and records that
//!   numeric handle for `SendCommand`.
//! - A configuration given only by `name` (the string `nameOrConfig` form of
//!   `$startDebugging`) is resolved against cached
//!   `ProvidedConfigurations`/`ResolvedConfigurations` and
//!   `<folder>/.vscode/launch.json` (JSONC comments and trailing commas
//!   stripped) before the `type` lookup.
//! - Refuses a missing `type` field (mechanism: `Result` returning
//!   `InvalidArgument`) and a null/undefined configuration-provider result
//!   (mechanism: `Result` returning `InvalidArgument`); adapter setup and
//!   reverse-RPC errors propagate.
//! - `MUST` register unknown descriptor types without a spawn and log a warning
//!   (mechanism: `match` default arm).
//!
//! ## Limits
//!
//! - When no configuration provider or adapter descriptor factory is registered
//!   for the debug type, or no provider advertised `resolveDebugConfiguration`,
//!   the corresponding reverse call is skipped (the raw configuration is used /
//!   the descriptor stays `null`).
//! - A named configuration that matches neither a cached provider configuration
//!   nor launch.json is left unchanged (the `type` lookup then fails as
//!   before).
//! - A failed `$substituteVariables` call only logs a warning; the
//!   unsubstituted resolved configuration is used so a missing variable
//!   resolver cannot block the session.
//! - Does not fail when session registration or the start notification fails;
//!   both only log a warning.
//! - A failed `$startDASession` call only logs a warning; the handle recorded
//!   before the call is removed and the session is still registered without an
//!   ext-host adapter handle (preserving the legacy `SendCommand` fallback).
//! - Native renderer ownership: `DebugProvider::IsStockDebugOwner()`
//!   (`NativeExtensionHostRPC::IsActive()`) is checked at the `Debug::ContractDebug`
//!   boundary (`ImplDebug::StartDebugging`), which returns a structured
//!   `NotImplemented` refusal before this module runs; the Mountain-native
//!   spawn/connect/inline adapter path below is the non-native fallback only
//!   (no renderer relay), so no build variant loses it.
//! - `implementation` adapters stay inside Cocoon; `SendCommand` routes their
//!   frames through `ExtHostDebugService.$sendDAMessage` with the handle
//!   allocated here.

#[cfg(test)]
mod Test {
	/// JSONC comments and trailing commas are stripped before launch.json is
	/// parsed.
	#[test]
	fn strips_jsonc_comments_and_trailing_commas() {
		let Clean = StripJSONC::Fn(
			r#"{
			// line comment
			"version": "0.2.0",
			/* block comment */
			"configurations": [
				{ "name": "Run", "type": "node", "request": "launch", },
			],
		}"#,
		);

		let Parsed:serde_json::Value =
			serde_json::from_str(&Clean).expect("clean JSON parses");

		assert_eq!(Parsed["version"], "0.2.0");

		assert_eq!(Parsed["configurations"][0]["name"], "Run");
	}

	use super::StripJSONC;
}

/// StripJSONC.
pub mod StripJSONC;

/// ResolveNamedConfiguration.
pub mod ResolveNamedConfiguration;

/// Fn.
pub mod Fn;

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};

use serde_json::{Value, json};

use tauri::Emitter;

use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
