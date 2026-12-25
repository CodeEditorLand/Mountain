//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::App: `app` overview snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"pid","uptime_ms","watches","debugserver",
//!   "route","ready":{"handle","runtime"},"lifecycle_phase","workspace":
//!   {"identifier","trusted","folder_count","folders","active_document",
//!   "open_document_count"},"extensions":{"count"},"commands":{"count"},
//!   "documents":{"count"},"windows":{"count"}}` from the live
//!   `ApplicationState`, the watcher ring and Tauri's window map.
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready` (mechanism: `?` on `Snapshot::StateOf`).
//!
//! ## Limits
//!
//! - `route` is the requested `LandRoute` preset (`default` when unset), not
//!   the resolved route record.
//! - `windows.count` is 0 when no handle is available; the other counts are
//!   point-in-time clones.

/// Answers the `app` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Workspace = &State.Workspace;

	let Folders = Workspace.GetWorkSpaceFolders();

	let Commands = State.Extension.Registry.GetCommands();

	let Extensions = State.Extension.ScannedExtensions.GetAll();

	let Documents = State.Feature.Documents.GetURIs();

	let Windows = match super::HandleOf() {
		Ok(Handle) => {
			use tauri::Manager;

			Handle.webview_windows().len()
		},

		Err(_) => 0,
	};

	let Watches = super::super::super::Buffer::Fn()
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.len();

	Reply::Ok(json!({
		"pid": std::process::id(),
		"uptime_ms": super::super::super::super::Config::Booted::Fn().elapsed().as_millis() as u64,
		"watches": Watches,
		"debugserver": std::env::var("DebugServer").unwrap_or_else(|_| String::from("off")),
		"route": super::super::Gates::Route(),
		"ready": {
			"handle": super::super::super::Handles::Get::Fn().is_some(),
			"runtime": super::RuntimeReady(),
		},
		"lifecycle_phase": State.Feature.Lifecycle.GetPhase(),
		"workspace": {
			"identifier": State.GetWorkSpaceIdentifier().ok(),
			"trusted": Workspace.GetTrustStatus(),
			"folder_count": Folders.len(),
			"folders": Folders.iter().map(|Each| Each.GetDisplayName()).collect::<Vec<_>>(),
			"active_document": Workspace.GetActiveDocumentURI(),
			"open_document_count": Documents.len(),
		},
		"extensions": { "count": Extensions.len() },
		"commands": { "count": Commands.len() },
		"documents": { "count": Documents.len() },
		"windows": { "count": Windows },
	}))
}

use serde_json::json;

use super::super::super::Reply;
