//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Workspace: `workspace` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"identifier","trusted",
//!   "configuration_path","memento_path","folder_count","folders":
//!   [<WorkSpaceFolderStateDTO>,...],"active_document",
//!   "open_document_count","open_documents":[uri,...],
//!   "workspace_configuration":<json>}` from the live `ApplicationState`
//!   workspace, configuration and open-document state.
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - Point-in-time clones; `identifier` is `null` when the hash cannot be
//!   computed and `memento_path` is `null` before a workspace memento path is
//!   known.

/// Answers the `workspace` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Workspace = &State.Workspace;

	let Folders = Workspace.GetWorkSpaceFolders();

	let Documents = State.Feature.Documents.GetURIs();

	let Memento = State
		.WorkSpaceMementoPath
		.lock()
		.as_ref()
		.map(|Each| Each.display().to_string());

	Reply::Ok(json!({
		"identifier": State.GetWorkSpaceIdentifier().ok(),
		"trusted": Workspace.GetTrustStatus(),
		"configuration_path": Workspace.GetConfigurationPath().map(|Each| Each.display().to_string()),
		"memento_path": Memento,
		"folder_count": Folders.len(),
		"folders": serde_json::to_value(&Folders).unwrap_or(Value::Null),
		"active_document": Workspace.GetActiveDocumentURI(),
		"open_document_count": Documents.len(),
		"open_documents": Documents,
		"workspace_configuration": State.Configuration.GetWorkSpaceConfiguration(),
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
