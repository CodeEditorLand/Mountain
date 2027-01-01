//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot: live JSON snapshots
//!
//! ## Contract
//!
//! - `StateOf() -> Result<Arc<ApplicationState>, Failure>`: the managed
//!   `ApplicationState` from the captured handle, or `not_ready`.
//! - `HandleOf() -> Result<AppHandle, Failure>`: the captured handle, or
//!   `not_ready`.
//! - `RuntimeReady() -> bool`: true once `ApplicationRunTime` is managed on the
//!   handle (i.e. `call` can dispatch).
//! - Leaves `App`, `Window`, `Workspace`, `DTO`, `Extensions`, `Icons`,
//!   `Configuration`, `Commands`: each answers one JSON snapshot form from real
//!   `ApplicationState` / Tauri window values.
//!
//! ## Limits
//!
//! - Snapshots are point-in-time clones; nothing is persisted or mutated.
//! - `Icons` and `Commands` combine the live WebView (`Eval::Run`) with real
//!   `ApplicationState` data; a piece with no source answers `err {"kind":
//!   "unavailable"}` or `null`, and no snapshot is ever synthesised.
//! - `Documents` reads open documents / the active editor from the live
//!   renderer (`Models`, `EditorGroups`, `CodeEditorService`) because
//!   `ApplicationState.Feature.Documents` and `Workspace.ActiveDocumentURI` are
//!   only fed by `model:open` / `sky:editor:*` events the live workbench does
//!   not emit for ordinary editor opens; `App`, `Workspace` and `DTO` prefer
//!   renderer data and fall back to Rust state with explicit `*_source` /
//!   `*_unavailable` markers.
//! - `Configuration::Resolve` returns the real workspace configuration layer:
//!   the `ApplicationState` slot when populated, else the workspace settings
//!   file (the slot is never written today; the loader merges workspace
//!   settings into `GlobalConfiguration`).

/// `app` overview snapshot.
#[path = "Snapshot/App.rs"]
pub mod App;

/// `window` snapshot.
#[path = "Snapshot/Window.rs"]
pub mod Window;

/// `workspace` snapshot.
#[path = "Snapshot/Workspace.rs"]
pub mod Workspace;

/// `dto` DTO/model snapshot.
#[path = "Snapshot/DTO.rs"]
pub mod DTO;

/// `extensions` snapshot.
#[path = "Snapshot/Extensions.rs"]
pub mod Extensions;

/// `icons` live codicon/extension icon snapshot.
#[path = "Snapshot/Icons.rs"]
pub mod Icons;

/// `config` / `configuration` snapshot.
#[path = "Snapshot/Configuration.rs"]
pub mod Configuration;

/// `commands` workbench enumeration with registry fallback.
#[path = "Snapshot/Commands.rs"]
pub mod Commands;

/// Live renderer document facts (open documents + active editor) via eval.
#[path = "Snapshot/Documents.rs"]
pub mod Documents;

/// The managed `ApplicationState`, or `not_ready`.
pub fn StateOf() -> Result<Arc<ApplicationState>, Failure> {

	super::super::Handles::State::Fn()
}

/// The captured `AppHandle`, or `not_ready`.
pub fn HandleOf() -> Result<tauri::AppHandle, Failure> {

	super::super::Handles::Get::Fn().ok_or_else(|| {
		Failure::New(
			"not_ready",

			"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
		)
	})
}

/// True once `ApplicationRunTime` is managed on the captured handle.
pub fn RuntimeReady() -> bool {

	match super::super::Handles::Get::Fn() {
		Some(Handle) => {
			use tauri::Manager;

			Handle.try_state::<Arc<ApplicationRunTime>>().is_some()
		},

		None => false,
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

use super::super::Reply::Failure;
