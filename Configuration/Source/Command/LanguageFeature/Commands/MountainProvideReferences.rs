//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideReferences: references command
//!
//! ## Contract
//!
//! - `MountainProvideReferences(application_handle, uri, position, context) ->
//!   Result<Value, String>`: `#[tauri::command]` that logs the request and
//!   delegates to `References::ProvideReferencesImpl`.
//! - `MUST` keep the `MountainProvideReferences` name: Tauri registers the
//!   command by its function name.
//! - Refuses nothing locally: errors from `ProvideReferencesImpl` propagate
//!   unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideReferencesImpl` owns
//!   validation and URI parsing.

#[command]
/// Tauri command returning reference locations for a URI and position.
///
/// # Errors
///
/// Propagates the error string from `ProvideReferencesImpl`.
pub async fn MountainProvideReferences(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing references for: {} at {:?}",

		uri,

		position
	);

	References::ProvideReferencesImpl(
		application_handle,

		uri,

		position,

		context,
	)
	.await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::References, dev_log};
