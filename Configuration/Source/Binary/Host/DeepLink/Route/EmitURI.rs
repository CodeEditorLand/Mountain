//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitURI: emit a URI target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <URI>) -> Result<(), String>`: parses
//!   the URI; a `file:` URI is routed through `EmitPath` (or
//!   `sky://editor/openDocument` when no file path can be extracted); every
//!   other URI emits `workbench.action.url.openUrl` with `[uri]`. Under
//!   `ReactorWorkspaceState` it is an `async fn` because the file path awaits
//!   the workspace reactor write; the default mode signature is synchronous.
//!
//! ## Limits
//!
//! - Invalid URIs return `Err(String)`.

/// Emits a URI as an editor open (for `file:`) or a workbench URL open.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub(super) fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	URI:&str,
) -> Result<(), String> {

	let Parsed = Url::parse(URI)
		.map_err(|Error| format!("invalid URI '{}': {}", URI, Error))?;

	if Parsed
		.scheme()
		.eq_ignore_ascii_case(Common::Generated::URISchemeRegistry::File)

	{
		if let Ok(Path) = Parsed.to_file_path() {
			return EmitPath::Fn(AppHandle, AppState, &Path);
		}

		return EmitEvent::Fn(
			AppHandle,

			"sky://editor/openDocument",

			json!({ "uri": URI, "viewColumn": Value::Null }),
		);
	}

	EmitCommand::Fn(AppHandle, "workbench.action.url.openUrl", json!([URI]))
}

/// `ReactorWorkspaceState` mode: awaits the file-path broadcast through the
/// workspace reactor.
#[cfg(feature = "ReactorWorkspaceState")]
pub(super) async fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	URI:&str,
) -> Result<(), String> {

	let Parsed = Url::parse(URI)
		.map_err(|Error| format!("invalid URI '{}': {}", URI, Error))?;

	if Parsed
		.scheme()
		.eq_ignore_ascii_case(Common::Generated::URISchemeRegistry::File)

	{
		if let Ok(Path) = Parsed.to_file_path() {
			return EmitPath::Fn(AppHandle, AppState, &Path).await;
		}

		return EmitEvent::Fn(
			AppHandle,

			"sky://editor/openDocument",

			json!({ "uri": URI, "viewColumn": Value::Null }),
		);
	}

	EmitCommand::Fn(AppHandle, "workbench.action.url.openUrl", json!([URI]))
}

use serde_json::{Value, json};

use tauri::AppHandle;

use url::Url;

use super::{EmitCommand, EmitEvent, EmitPath};

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
