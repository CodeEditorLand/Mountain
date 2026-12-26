//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideCodeActions: code-actions command
//!
//! ## Contract
//!
//! - `MountainProvideCodeActions(application_handle, uri, position, context) ->
//!   Result<Value, String>`: `#[tauri::command]` that logs the request and
//!   delegates to `CodeActions::ProvideCodeActionsImpl`.
//! - `MUST` keep the `MountainProvideCodeActions` name: Tauri registers the
//!   command by its function name.
//! - Refuses nothing locally: errors from `ProvideCodeActionsImpl` propagate
//!   unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideCodeActionsImpl` owns
//!   validation and URI parsing.

#[command]
/// Tauri command returning code actions for a URI and range or selection.
///
/// # Errors
///
/// Propagates the error string from `ProvideCodeActionsImpl`.
pub async fn MountainProvideCodeActions(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing code actions for: {} at {:?}",

		uri,

		position
	);

	CodeActions::ProvideCodeActionsImpl(
		application_handle,

		uri,

		position,

		context,
	)
	.await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::CodeActions, dev_log};
