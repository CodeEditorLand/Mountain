//! # LibraryMountain::Binary::DeepLink::Route: emit file and URI targets to Sky
//!
//! ## Contract
//!
//! - `Emit(<AppHandle>, <ApplicationState>, <Target>) -> Result<(), String>`:
//!   routes one target to the workbench over existing `sky://` channels and
//!   workspace state.
//!   - `Target::Path` and `file:` URIs: a directory replaces the workspace
//!     folder set through `WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast`
//!     (state mutation, `sky://workspaces/changed` and the Cocoon
//!     `$deltaWorkSpaceFolders` delta - the same path
//!     `MountainWorkSpaceOpenFolder` uses); every other file emits
//!     `sky://editor/openDocument` with `{ uri, viewColumn: null }` (the same
//!     event `WorkspaceProvider::OpenFile` emits, which Sky maps to
//!     `vscode.open`).
//!   - Every other `scheme://` URI (`land://`, `fiddee://`, `vscode://`, ...)
//!     emits `sky://command/execute` for `workbench.action.url.openUrl` with
//!     `[uri]`; the workbench's URL service dispatches to registered extension
//!     URI handlers (`ExtHostUrls` / `registerUriHandler`).
//! - `MUST` emit on the `main` webview when it exists, falling back to an
//!   app-wide emit; the caller (`Deliver`) guarantees the workbench is at
//!   Restored first.
//! - Refuses a URI that `url::Url::parse` rejects, a path that cannot be turned
//!   into a `file:` / directory URL, and a folder DTO that fails validation
//!   with `Err(String)`.
//!
//! ## Limits
//!
//! - Fire-and-forget: an `Ok(())` only proves the event was emitted, not that
//!   the workbench opened or handled it.
//! - Directory targets replace the current folder set (the semantics of
//!   `MountainWorkSpaceOpenFolder`); merging into an existing multi-root
//!   workspace is not attempted.
//! - Does not validate that a file path exists before emitting; a missing file
//!   is reported by the workbench's `vscode.open`.
//! - Does not register OS protocol handlers; `Register` owns that opt-in step.

use std::path::Path;

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};
use url::Url;

use super::Parse::Target;
use crate::ApplicationState::{
	DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	State::{
		ApplicationState::ApplicationState,
		WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
	},
};

/// Routes one target to the workbench over existing `sky://` channels and
/// workspace state.
pub fn Emit(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Target:&Target,
) -> Result<(), String> {
	match Target {
		Target::Path(Path) => EmitPath(AppHandle, AppState, Path),

		Target::Uri(Uri) => EmitUri(AppHandle, AppState, Uri),
	}
}

/// Emits a filesystem path as an editor open or a workspace-folder open.
fn EmitPath(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {
	let Canonical = Path.canonicalize().unwrap_or_else(|_| Path.to_path_buf());

	if Canonical.is_dir() {
		return EmitDirectory(AppHandle, AppState, &Canonical);
	}

	let FileURL = Url::from_file_path(&Canonical)
		.or_else(|_| Url::from_file_path(Path))
		.map_err(|()| {
			format!("cannot build a file URL for {}", Path.display())
		})?;

	EmitEvent(
		AppHandle,
		"sky://editor/openDocument",
		json!({ "uri": FileURL.as_str(), "viewColumn": Value::Null }),
	)
}

/// Emits a URI as an editor open (for `file:`) or a workbench URL open.
fn EmitUri(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Uri:&str,
) -> Result<(), String> {
	let Parsed = Url::parse(Uri)
		.map_err(|Error| format!("invalid URI '{}': {}", Uri, Error))?;

	if Parsed.scheme().eq_ignore_ascii_case("file") {
		if let Ok(Path) = Parsed.to_file_path() {
			return EmitPath(AppHandle, AppState, &Path);
		}

		return EmitEvent(
			AppHandle,
			"sky://editor/openDocument",
			json!({ "uri": Uri, "viewColumn": Value::Null }),
		);
	}

	EmitCommand(AppHandle, "workbench.action.url.openUrl", json!([Uri]))
}

/// Replaces the workspace folder set with one directory through the existing
/// `WorkSpaceDelta` broadcast path.
fn EmitDirectory(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {
	let FolderURL = Url::from_directory_path(Path).map_err(|()| {
		format!("cannot build a directory URL for {}", Path.display())
	})?;

	let Name = Path
		.file_name()
		.and_then(|Name| Name.to_str())
		.map(str::to_string)
		.unwrap_or_else(|| Path.display().to_string());

	let Folder = WorkSpaceFolderStateDTO::New(FolderURL, Name, 0)
		.map_err(|Error| format!("workspace folder: {}", Error))?;

	UpdateWorkSpaceFoldersAndBroadcast(
		AppHandle,
		&AppState.Workspace,
		vec![Folder],
	);

	Ok(())
}

/// Emits `sky://command/execute` with `{ id, args }`, the payload
/// `Sky/Bridge/InstallCommands.ts` maps onto `ICommandService.executeCommand`.
fn EmitCommand(
	AppHandle:&AppHandle,

	ID:&str,

	Args:Value,
) -> Result<(), String> {
	EmitEvent(
		AppHandle,
		"sky://command/execute",
		json!({ "args": Args, "id": ID }),
	)
}

/// Emits one `sky://` event on the `main` webview, or app-wide when it does
/// not exist yet.
fn EmitEvent(
	AppHandle:&AppHandle,

	Channel:&str,

	Payload:Value,
) -> Result<(), String> {
	if let Some(MainWindow) = AppHandle.get_webview_window("main") {
		MainWindow
			.emit(Channel, Payload)
			.map_err(|Error| format!("emit '{}': {}", Channel, Error))
	} else {
		AppHandle
			.emit(Channel, Payload)
			.map_err(|Error| format!("emit '{}': {}", Channel, Error))
	}
}
