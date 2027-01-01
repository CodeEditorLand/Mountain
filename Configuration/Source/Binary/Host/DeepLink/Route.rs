//! # LibraryMountain::Binary::Host::DeepLink::Route: emit file and URI targets to Sky
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Target>) -> Result<(), String>`:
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
//!     URI handlers (`ExtHostURLs` / `registerUriHandler`).
//!   - `Target::Goto` emits `_workbench.open` with the file URI components and
//!     a selection for the requested line/character; `Target::Diff` emits
//!     `_workbench.diff` for the two files; `Target::Merge` emits
//!     `_open.mergeEditor` with the four merge paths; `Target::Command` emits
//!     the workbench command identifier with its JSON arguments.
//! - Under `ReactorWorkspaceState` `Fn` is an `async fn` because a directory
//!   target awaits the workspace reactor write through `EmitDirectory`; the
//!   default mode signature is synchronous.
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
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Emit a filesystem path as an editor open or workspace-folder open.
pub mod EmitPath;

/// Emit a URI as an editor open or workbench URL open.
pub mod EmitURI;

/// Replace the workspace folder set with one directory.
pub mod EmitDirectory;

/// Emit `sky://command/execute`.
pub mod EmitCommand;

/// Emit one `sky://` event on the `main` webview.
pub mod EmitEvent;

/// Emit a goto target as `_workbench.open` with a line/character selection.
pub mod EmitGoto;

/// Emit a diff target as `_workbench.diff`.
pub mod EmitDiff;

/// Emit a merge target as `_open.mergeEditor`.
pub mod EmitMerge;

/// Emit a CLI workbench command invocation.
pub mod EmitInvocation;

/// Routes one target to the workbench over existing `sky://` channels and
/// workspace state.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub fn Fn(
	AppHandle: &AppHandle,

	AppState: &ApplicationState,

	Target: &Target,
) -> Result<(), String> {
	match Target {
		Target::Path(Path) => EmitPath::Fn(AppHandle, AppState, Path),

		Target::URI(URI) => EmitURI::Fn(AppHandle, AppState, URI),

		Target::Goto(Row) => EmitGoto::Fn(AppHandle, Row),

		Target::Diff(Paths) => EmitDiff::Fn(AppHandle, Paths),

		Target::Merge(Paths) => EmitMerge::Fn(AppHandle, Paths),

		Target::Command(Row) => EmitInvocation::Fn(AppHandle, Row),
	}
}

/// Routes one target to the workbench over existing `sky://` channels and
/// workspace state.
///
/// `ReactorWorkspaceState` mode: awaits the workspace reactor write for a
/// directory target.
#[cfg(feature = "ReactorWorkspaceState")]
pub async fn Fn(
	AppHandle: &AppHandle,

	AppState: &ApplicationState,

	Target: &Target,
) -> Result<(), String> {
	match Target {
		Target::Path(Path) => EmitPath::Fn(AppHandle, AppState, Path).await,

		Target::URI(URI) => EmitURI::Fn(AppHandle, AppState, URI).await,

		Target::Goto(Row) => EmitGoto::Fn(AppHandle, Row),

		Target::Diff(Paths) => EmitDiff::Fn(AppHandle, Paths),

		Target::Merge(Paths) => EmitMerge::Fn(AppHandle, Paths),

		Target::Command(Row) => EmitInvocation::Fn(AppHandle, Row),
	}
}

use tauri::AppHandle;

use super::Parse::Target::Enum as Target;
use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
