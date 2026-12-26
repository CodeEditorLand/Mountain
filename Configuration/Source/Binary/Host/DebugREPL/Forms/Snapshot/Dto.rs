//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Dto: `dto` DTO/model snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"window_state":<WindowStateDTO>,
//!   "workspace_folders":[<WorkSpaceFolderStateDTO>,...],"open_documents":
//!   {<uri>:{"uri","language","version","line_count","dirty","source"}},
//!   "open_documents_source":"renderer"|"state",
//!   "open_documents_live_unavailable":<reason|null>,
//!   "extension_descriptions":N,"configuration":{"global_keys",
//!   "workspace_keys","memory_keys","workspace_source","workspace_path",
//!   "workspace_reason"}}`.
//! - `open_documents` prefers the live renderer's Monaco model summaries
//!   (`Snapshot::Documents::Read`) and falls back to the
//!   `ApplicationState.Feature.Documents` `DocumentStateDTO` summaries.
//! - `configuration.workspace_keys` counts the real workspace layer from
//!   `Snapshot::Configuration::Resolve` (slot when populated, else the
//!   workspace settings file), with `workspace_source`/`workspace_path`/
//!   `workspace_reason` for provenance.
//! - Refuses a missing handle or unmanaged `ApplicationState` with `not_ready`.
//!
//! ## Limits
//!
//! - Open-document entries are summaries, not the full `DocumentStateDTO` text:
//!   lines are counted, never echoed. Live model entries carry `language`,
//!   `version`, `line_count` and (when the model exposes it) `dirty`;
//!   `readonly` is only present on Rust-state entries. Full extension
//!   descriptions are returned by `extensions`; full configuration trees by
//!   `config`. The live document read is bounded to `Documents::DefaultTimeout`
//!   (2000 ms).

/// Answers the `dto` form.
pub fn Fn() -> String {

	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Folders = State.Workspace.GetWorkSpaceFolders();

	let Window = State.Workspace.GetWindowState();

	let Extensions = State.Extension.ScannedExtensions.GetAll();

	let RustDocuments:serde_json::Map<String, Value> = State
		.Feature
		.Documents
		.GetAll()
		.into_iter()
		.map(|(Uri, Document)| {
			(
				Uri,

				json!({
					"dirty": Document.IsDirty,
					"language": Document.LanguageIdentifier,
					"line_count": Document.Lines.len(),
					"readonly": Document.IsReadonly,
					"source": "state",
					"uri": Document.URI.to_string(),
					"version": Document.Version,
				}),
			)
		})
		.collect();

	let Live = super::Documents::Read();

	let (OpenDocuments, OpenDocumentsSource) = match Live.Available {
		true => {
			let mut Map = serde_json::Map::new();

			for Model in &Live.Models {
				if let Some(Uri) = Model.get("uri").and_then(Value::as_str) {
					Map.insert(
						Uri.to_string(),

						json!({
							"dirty": Model.get("dirty").cloned().unwrap_or(Value::Null),
							"language": Model.get("language").cloned().unwrap_or(Value::Null),
							"line_count": Model.get("line_count").cloned().unwrap_or(Value::Null),
							"source": "renderer",
							"uri": Uri,
							"version": Model.get("version").cloned().unwrap_or(Value::Null),
						}),
					);
				}
			}

			if Map.is_empty() {
				for Uri in Live.Uris() {
					Map.insert(
						Uri.clone(),

						json!({ "source": "renderer-editor-group", "uri": Uri }),
					);
				}
			}

			(Map, "renderer")
		},

		false => (RustDocuments, "state"),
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

	let Configuration = &State.Configuration;

	let Keys = |Value:Value| -> usize {
		Value.as_object().map(|Each| Each.len()).unwrap_or(0)
	};

	Reply::Ok(json!({
		"configuration": {
			"global_keys": Keys(Configuration.GetGlobalConfiguration()),
			"memory_keys": Keys(Configuration.GetMemoryConfiguration()),
			"workspace_keys": Keys(Layer.Value),
			"workspace_path": Layer.Path,
			"workspace_reason": Layer.Reason,
			"workspace_source": Layer.Source,
		},
		"extension_descriptions": Extensions.len(),
		"open_documents": OpenDocuments,
		"open_documents_live_unavailable": LiveUnavailable,
		"open_documents_source": OpenDocumentsSource,
		"window_state": serde_json::to_value(&Window).unwrap_or(Value::Null),
		"workspace_folders": serde_json::to_value(&Folders).unwrap_or(Value::Null),
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
