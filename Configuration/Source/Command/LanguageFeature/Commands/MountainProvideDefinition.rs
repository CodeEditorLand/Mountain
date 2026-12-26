//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideDefinition: definition command
//!
//! ## Contract
//!
//! - `MountainProvideDefinition(application_handle, uri, position) ->
//!   Result<Value, String>`: `#[tauri::command]` (go-to-definition) that logs
//!   the request and delegates to `Definition::ProvideDefinitionImpl`.
//! - `MUST` keep the `MountainProvideDefinition` name: Tauri registers the
//!   command by its function name.
//! - Refuses nothing locally: errors from `ProvideDefinitionImpl` propagate
//!   unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideDefinitionImpl` owns
//!   validation and URI parsing.

#[command]
/// Tauri command returning go-to-definition locations for a URI and position.
///
/// # Errors
///
/// Propagates the error string from `ProvideDefinitionImpl`.
pub async fn MountainProvideDefinition(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing definition for: {} at {:?}",

		uri,

		position
	);

	Definition::ProvideDefinitionImpl(application_handle, uri, position).await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::Definition, dev_log};
