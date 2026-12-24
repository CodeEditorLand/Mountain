//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorEdit: leaf

/// Records an edit, marks the document dirty and emits the Sky update.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	EditID:u32,

	Label:&str,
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
					At:NowMillis(),
					EditID,
					Label:Label.to_string(),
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
			"editId": EditID,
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
use bbtree::BBTreeMap;
use Common::{
	CustomEditor,
	CustomEditor::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::State::LookupSidecarForViewType::Fn as LookupSidecarForViewType;
use super::super::Types::CustomEditorPhase::Enum as CustomEditorPhase;
use super::super::Types::CustomEditorEdit::Struct as CustomEditorEdit;
use super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::State::WithDocuments::Fn as WithDocuments;
use super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
use super::super::State::NowMillis::Fn as NowMillis;
use super::super::Operations::NewDocumentState::Fn as NewDocumentState;
use super::super::Operations::EmitSky::Fn as EmitSky;
