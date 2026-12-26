//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::App: `app` overview snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"pid","uptime_ms","watches","debugserver",
//!   "route","ready":{"handle","runtime"},"lifecycle_phase","workspace":
//!   {"identifier","trusted","folder_count","folders","active_document",
//!   "active_document_source","open_document_count","open_documents_source",
//!   "open_documents","rust_open_document_count","rust_active_document"},
//!   "extensions":{"count"},"commands":{"count"},"documents":{"count",
//!   "source","rust_count","live_unavailable"},"windows":{"count"}}`.
//! - Documents and the active document prefer the live renderer
//!   (`Snapshot::Documents::Read`: Monaco models / editor groups /
//!   `CodeEditorService` via eval) and fall back to
//!   `ApplicationState.Feature.Documents` / `Workspace.ActiveDocumentURI`;
//!   `source` is `renderer`, `state` or (for the active document) `none`, and
//!   `live_unavailable` carries the eval failure when the renderer could not be
//!   read.
//! - Refuses a missing handle or unmanaged `ApplicationState` with `not_ready`
//!   (mechanism: `match` on `Snapshot::StateOf`).
//!
//! ## Limits
//!
//! - `route` is the requested `LandRoute` preset (`default` when unset), not
//!   the resolved route record.
//! - `windows.count` is 0 when no handle is available; the other counts are
//!   point-in-time clones. The live document read is bounded to
//!   `Documents::DefaultTimeout` (2000 ms); on timeout the Rust state is
//!   reported with `source:"state"` and the reason in `live_unavailable`.
//! - `commands.count` is Mountain's registry count, not the workbench command
//!   list (use the `commands` form for that).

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

	let RustDocuments = State.Feature.Documents.GetURIs();

	let RustActive = Workspace.GetActiveDocumentURI();

	let Live = super::Documents::Read();

	let LiveUris = Live.Uris();

	let (DocumentCount, DocumentSource, DocumentUris) = match Live.Available {
		true => (LiveUris.len(), "renderer", LiveUris),

		false => (RustDocuments.len(), "state", RustDocuments.clone()),
	};

	let (ActiveDocument, ActiveSource) = match Live.Active.clone() {
		Some(Uri) => (Some(Uri), "renderer"),

		None => {
			match RustActive.clone() {
				Some(Uri) => (Some(Uri), "state"),

				None => (None, "none"),
			}
		},
	};

	let LiveUnavailable = match Live.Available {
		true => Value::Null,

		false => {
			json!(Live.Reason.clone().unwrap_or_else(|| {
				String::from("no renderer document service exposed")
			}))
		},
	};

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
		"commands": { "count": Commands.len() },
		"debugserver": std::env::var("DebugServer").unwrap_or_else(|_| String::from("off")),
		"documents": {
			"count": DocumentCount,
			"live_unavailable": LiveUnavailable,
			"rust_count": RustDocuments.len(),
			"source": DocumentSource,
		},
		"extensions": { "count": Extensions.len() },
		"lifecycle_phase": State.Feature.Lifecycle.GetPhase(),
		"pid": std::process::id(),
		"ready": {
			"handle": super::super::super::Handles::Get::Fn().is_some(),
			"runtime": super::RuntimeReady(),
		},
		"route": super::super::Gates::Route(),
		"uptime_ms": super::super::super::super::Config::Booted::Fn().elapsed().as_millis() as u64,
		"watches": Watches,
		"windows": { "count": Windows },
		"workspace": {
			"active_document": ActiveDocument,
			"active_document_source": ActiveSource,
			"folder_count": Folders.len(),
			"folders": Folders.iter().map(|Each| Each.GetDisplayName()).collect::<Vec<_>>(),
			"identifier": State.GetWorkSpaceIdentifier().ok(),
			"open_document_count": DocumentCount,
			"open_documents": DocumentUris,
			"open_documents_source": DocumentSource,
			"rust_active_document": RustActive,
			"rust_open_document_count": RustDocuments.len(),
			"trusted": Workspace.GetTrustStatus(),
		},
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
