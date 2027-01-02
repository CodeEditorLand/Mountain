//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorEdit: records an edit, marks the document dirty and emits the Sky update

/// Records an edit, marks the document dirty and emits the Sky update.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle<tauri::Wry>,

	ViewType: &str,

	Resource: &str,

	EditID: u32,

	Label: &str,
) -> Option<CustomEditorDocumentState> {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State =
		WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
			let mut State = Documents.get_cloned(&Key).unwrap_or_else(|| {
				NewDocumentState(
					ViewType,
					Resource,
					&LookupSidecarForViewType(ViewType),
					true,
				)
			});

			if !State.Edits.iter().any(|Edit| Edit.EditID == EditID) {
				State.Edits.push(CustomEditorEdit {
					At: NowMillis(),
					EditID,
					Label: Label.to_string(),
				});
			}

			State.CurrentEditIndex = State.Edits.len() as i64 - 1;

			State.Phase = CustomEditorPhase::Edited;

			State.Dirty = true;

			let _ = Documents.insert(Key.clone(), State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"editID": EditID,
			"edits": [],
			"label": Label,
			"phase": State.Phase.AsStr(),
			"uri": Resource,
			"viewType": ViewType,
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
	Operations::{
		CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
		EmitSky::Fn as EmitSky,
		NewDocumentState::Fn as NewDocumentState,
	},
	State::{
		LookupSidecarForViewType::Fn as LookupSidecarForViewType,
		NowMillis::Fn as NowMillis,
		WithDocuments::Fn as WithDocuments,
	},
	Types::{
		CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
		CustomEditorEdit::TypesCustomEditorEdit as CustomEditorEdit,
		CustomEditorPhase::TypesCustomEditorPhase as CustomEditorPhase,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
