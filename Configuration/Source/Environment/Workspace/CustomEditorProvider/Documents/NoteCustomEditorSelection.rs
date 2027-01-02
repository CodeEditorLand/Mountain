//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorSelection: records the ext-host text-editor selection snapshot for `Handle`

/// Records the ext-host text-editor selection snapshot for `Handle`.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle<tauri::Wry>,

	Handle: &str,

	Selection: Value,
) -> Option<CustomEditorDocumentState> {
	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let Entries: Vec<(String, CustomEditorDocumentState)> =
				Documents.range_cloned::<String, _>(..).collect();

			for (Key, mut State) in Entries {
				if State.Handle.as_deref() != Some(Handle) {
					continue;
				}

				State.Selection = Some(Selection);

				let _ = Documents.insert(Key, State.clone());

				return Some(State);
			}

			None
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"selection": State.Selection,
			"uri": State.Resource,
			"viewType": State.ViewType,
		}),
	);

	Some(State)
}

use std::sync::{Arc, Mutex, OnceLock};

use Common::{
	CustomEditor,
	CustomEditor::ContractCustomEditor as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Operations::EmitSky::Fn as EmitSky,
	State::WithDocuments::Fn as WithDocuments,
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
