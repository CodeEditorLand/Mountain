//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideCompletions: completions command
//!
//! ## Contract
//!
//! - `MountainProvideCompletions(application_handle, uri, position, context) ->
//!   Result<Value, String>`: `#[tauri::command]` that logs the request and
//!   delegates to `Completions::ProvideCompletionsImpl`.
//! - `MUST` keep the `MountainProvideCompletions` name: Tauri registers the
//!   command by its function name.
//! - Refuses nothing locally: errors from `ProvideCompletionsImpl` propagate
//!   unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideCompletionsImpl` owns
//!   validation and parsing.

#[command]
/// Tauri command returning completion suggestions at a URI and position.
///
/// # Errors
///
/// Propagates the error string from `ProvideCompletionsImpl`.
pub async fn MountainProvideCompletions(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,

	context:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing completions for: {} at {:?}",

		uri,

		position
	);

	Completions::ProvideCompletionsImpl(
		application_handle,

		uri,

		position,

		context,
	)
	.await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::Completions, dev_log};
