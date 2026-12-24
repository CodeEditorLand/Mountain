//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitUri: emit a URI target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Uri>) -> Result<(), String>`:
//!   parses the URI; a `file:` URI is routed through `EmitPath` (or
//!   `sky://editor/openDocument` when no file path can be extracted); every
//!   other URI emits `workbench.action.url.openUrl` with `[uri]`.
//!
//! ## Limits
//!
//! - Invalid URIs return `Err(String)`.

/// Emits a URI as an editor open (for `file:`) or a workbench URL open.
pub(super) fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Uri:&str,
) -> Result<(), String> {
	let Parsed = Url::parse(Uri)
		.map_err(|Error| format!("invalid URI '{}': {}", Uri, Error))?;

	if Parsed.scheme().eq_ignore_ascii_case("file") {
		if let Ok(Path) = Parsed.to_file_path() {
			return EmitPath::Fn(AppHandle, AppState, &Path);
		}

		return EmitEvent::Fn(
			AppHandle,
			"sky://editor/openDocument",
			json!({ "uri": Uri, "viewColumn": Value::Null }),
		);
	}

	EmitCommand::Fn(AppHandle, "workbench.action.url.openUrl", json!([Uri]))
}

use serde_json::{Value, json};
use tauri::AppHandle;
use url::Url;

use super::EmitCommand;
use super::EmitEvent;
use super::EmitPath;
use crate::ApplicationState::State::ApplicationState::Struct as ApplicationState;
