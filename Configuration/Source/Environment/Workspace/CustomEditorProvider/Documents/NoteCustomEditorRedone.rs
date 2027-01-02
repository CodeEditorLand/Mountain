//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorRedone: records a redone edit and its resulting dirty flag

/// Records a redone edit and its resulting dirty flag.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle<tauri::Wry>,

	ViewType: &str,

	Resource: &str,

	EditID: u32,

	IsDirty: bool,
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

			State.Phase = CustomEditorPhase::Redone;

			State.Dirty = IsDirty;

			if let Some(Position) =
				State.Edits.iter().position(|Edit| Edit.EditID == EditID)
			{
				State.CurrentEditIndex = Position as i64;
			} else if State.CurrentEditIndex + 1 < State.Edits.len() as i64 {
				State.CurrentEditIndex += 1;
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"editID": EditID,
			"edits": [],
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
		WithDocuments::Fn as WithDocuments,
	},
	Types::{
		CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
		CustomEditorPhase::TypesCustomEditorPhase as CustomEditorPhase,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
