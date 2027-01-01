//! # LibraryMountain::Command::LanguageFeature::Commands::MountainProvideHover: hover command
//!
//! ## Contract
//!
//! - `MountainProvideHover(application_handle, uri, position) -> Result<Value,
//!   String>`: `#[tauri::command]` (hover at cursor) that logs the request and
//!   delegates to `Hover::ProvideHoverImpl`.
//! - `MUST` keep the `MountainProvideHover` name: Tauri registers the command
//!   by its function name.
//! - Refuses nothing locally: errors from `ProvideHoverImpl` propagate
//!   unchanged as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate or parse arguments; `ProvideHoverImpl` owns validation
//!   and URI parsing.

#[command]
/// Tauri command returning hover information for a URI and position.
///
/// # Errors
///
/// Propagates the error string from `ProvideHoverImpl`.
pub async fn MountainProvideHover(
	application_handle:AppHandle<Wry>,

	uri:String,

	position:Value,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"[Language Feature] Providing hover for: {} at {:?}",

		uri,

		position
	);

	Hover::ProvideHoverImpl(application_handle, uri, position).await
}

use serde_json::Value;

use tauri::{AppHandle, Wry, command};

use crate::{Command::LanguageFeature::Providers::Hover, dev_log};
