//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Dto: `dto` DTO/model snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"window_state":<WindowStateDTO>,
//!   "workspace_folders":[<WorkSpaceFolderStateDTO>,...],"open_documents":
//!   {<uri>:{"uri","language","version","dirty","readonly","line_count"}},
//!   "extension_descriptions":N,"configuration":{"global_keys",
//!   "workspace_keys","memory_keys"}}` from the live `ApplicationState`.
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - Open-document entries are summaries, not the full `DocumentStateDTO`
//!   text: lines are counted, never echoed. Full extension descriptions are
//!   returned by `extensions`; full configuration trees by `config`.

/// Answers the `dto` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Folders = State.Workspace.GetWorkSpaceFolders();

	let Window = State.Workspace.GetWindowState();

	let Extensions = State.Extension.ScannedExtensions.GetAll();

	let Documents:serde_json::Map<String, Value> = State
		.Feature
		.Documents
		.GetAll()
		.into_iter()
		.map(|(Uri, Document)| {
			(
				Uri,
				json!({
					"uri": Document.URI.to_string(),
					"language": Document.LanguageIdentifier,
					"version": Document.Version,
					"dirty": Document.IsDirty,
					"readonly": Document.IsReadonly,
					"line_count": Document.Lines.len(),
				}),
			)
		})
		.collect();

	let Configuration = &State.Configuration;

	let Keys = |Value:Value| -> usize {
		Value.as_object().map(|Each| Each.len()).unwrap_or(0)
	};

	Reply::Ok(json!({
		"window_state": serde_json::to_value(&Window).unwrap_or(Value::Null),
		"workspace_folders": serde_json::to_value(&Folders).unwrap_or(Value::Null),
		"open_documents": Documents,
		"extension_descriptions": Extensions.len(),
		"configuration": {
			"global_keys": Keys(Configuration.GetGlobalConfiguration()),
			"workspace_keys": Keys(Configuration.GetWorkSpaceConfiguration()),
			"memory_keys": Keys(Configuration.GetMemoryConfiguration()),
		},
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
