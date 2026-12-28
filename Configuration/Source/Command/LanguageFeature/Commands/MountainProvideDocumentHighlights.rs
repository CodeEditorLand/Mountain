//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideDocumentHighlights: highlights command
//!
//! ## Contract
//!
//! - `MountainProvideDocumentHighlights(application_handle, uri, position) ->
//!   Result<Value, String>`: `#[tauri::command]` that logs the request and
//!   delegates to `Highlights::ProvideDocumentHighlightsImpl`.
//! - `MUST` keep the `MountainProvideDocumentHighlights` name: Tauri registers
//!   the command by its function name.
//! - Refuses nothing locally: errors from `ProvideDocumentHighlightsImpl`
//!   propagate unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideDocumentHighlightsImpl` owns
//!   validation and URI parsing.

#[command]
/// Tauri command returning document highlights for a URI and position.
///
/// # Errors
///
/// Propagates the error string from `ProvideDocumentHighlightsImpl`.
pub async fn MountainProvideDocumentHighlights(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing document highlights for: {} at {:?}",

		uri,

		position
	);

	Highlights::ProvideDocumentHighlightsImpl(application_handle, uri, position)
		.await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::Highlights, dev_log};
