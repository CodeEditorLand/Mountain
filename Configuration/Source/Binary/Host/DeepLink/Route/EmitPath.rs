//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitPath: emit a path target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Path>) -> Result<(), String>`:
//!   canonicalises the path (best effort); a directory is emitted through
//!   `EmitDirectory`, otherwise `sky://editor/openDocument` is emitted with a
//!   `file:` URL and `viewColumn: null`.
//!
//! ## Limits
//!
//! - Does not check that the file exists; a URL-build failure returns
//!   `Err(String)`.

/// Emits a filesystem path as an editor open or a workspace-folder open.
pub(super) fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {
	let Canonical = Path.canonicalize().unwrap_or_else(|_| Path.to_path_buf());

	if Canonical.is_dir() {
		return EmitDirectory::Fn(AppHandle, AppState, &Canonical);
	}

	let FileURL = Url::from_file_path(&Canonical)
		.or_else(|_| Url::from_file_path(Path))
		.map_err(|()| {
			format!("cannot build a file URL for {}", Path.display())
		})?;

	EmitEvent::Fn(
		AppHandle,
		"sky://editor/openDocument",
		json!({ "uri": FileURL.as_str(), "viewColumn": Value::Null }),
	)
}

use std::path::Path;

use serde_json::{Value, json};
use tauri::AppHandle;
use url::Url;

use super::EmitDirectory;
use super::EmitEvent;
use crate::ApplicationState::State::ApplicationState::Struct as ApplicationState;
