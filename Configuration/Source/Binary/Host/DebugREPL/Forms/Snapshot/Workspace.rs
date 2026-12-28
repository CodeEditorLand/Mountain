//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Workspace: `workspace` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"identifier","trusted",
//!   "configuration_path","workspace_settings_path","memento_path",
//!   "folder_count","folders":[<WorkSpaceFolderStateDTO>,...],
//!   "active_document","active_document_source","open_document_count",
//!   "open_documents","open_documents_source","rust_open_document_count",
//!   "rust_active_document","live_documents_unavailable",
//!   "workspace_configuration","workspace_configuration_source",
//!   "workspace_configuration_path","workspace_configuration_reason"}`.
//! - Documents and the active document prefer the live renderer
//!   (`Snapshot::Documents::Read`) and fall back to
//!   `ApplicationState.Feature.Documents` / `Workspace.ActiveDocumentURI` with
//!   `*_source` = `renderer` | `state` (active: also `none`) and the eval
//!   failure in `live_documents_unavailable`.
//! - `workspace_configuration` is the real workspace layer from
//!   `Snapshot::Configuration::Resolve` (ApplicationState slot when populated,
//!   else the workspace settings file), with its source, path and an explicit
//!   reason when unavailable; `configuration_path` is the raw
//!   `Workspace.GetConfigurationPath()` value (Mountain never sets it today, so
//!   it is usually `null`; `workspace_settings_path` is the resolved one).
//! - Refuses a missing handle or unmanaged `ApplicationState` with `not_ready`.
//!
//! ## Limits
//!
//! - Point-in-time clones; `identifier` is `null` when the hash cannot be
//!   computed and `memento_path` is `null` before a workspace memento path is
//!   known. The live document read is bounded to `Documents::DefaultTimeout`
//!   (2000 ms).

/// Answers the `workspace` form.
pub fn Fn() -> String {

	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Workspace = &State.Workspace;

	let Folders = Workspace.GetWorkSpaceFolders();

	let RustDocuments = State.Feature.Documents.GetURIs();

	let RustActive = Workspace.GetActiveDocumentURI();

	let Live = super::Documents::Read();

	let LiveURIs = Live.URIs();

	let (Documents, DocumentsSource) = match Live.Available {
		true => (LiveURIs, "renderer"),

		false => (RustDocuments.clone(), "state"),
	};

	let (ActiveDocument, ActiveSource) = match Live.Active.clone() {
		Some(URI) => (Some(URI), "renderer"),

		None => {
			match RustActive.clone() {
				Some(URI) => (Some(URI), "state"),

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

	let Layer = super::Configuration::Resolve(&State);

	let StateConfigPath =
		Workspace.GetConfigurationPath().map(|Each| Each.display().to_string());

	let Memento = State
		.WorkSpaceMementoPath
		.lock()
		.as_ref()
		.map(|Each| Each.display().to_string());

	Reply::Ok(json!({
		"active_document": ActiveDocument,
		"active_document_source": ActiveSource,
		"configuration_path": StateConfigPath,
		"folder_count": Folders.len(),
		"folders": serde_json::to_value(&Folders).unwrap_or(Value::Null),
		"identifier": State.GetWorkSpaceIdentifier().ok(),
		"live_documents_unavailable": LiveUnavailable,
		"memento_path": Memento,
		"open_document_count": Documents.len(),
		"open_documents": Documents,
		"open_documents_source": DocumentsSource,
		"rust_active_document": RustActive,
		"rust_open_document_count": RustDocuments.len(),
		"trusted": Workspace.GetTrustStatus(),
		"workspace_configuration": Layer.Value,
		"workspace_configuration_path": Layer.Path,
		"workspace_configuration_reason": Layer.Reason,
		"workspace_configuration_source": Layer.Source,
		"workspace_settings_path": Layer.Path.clone(),
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
