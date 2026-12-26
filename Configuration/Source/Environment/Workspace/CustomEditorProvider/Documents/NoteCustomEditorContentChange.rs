//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorContentChange: leaf

/// Records a content change, marks the document dirty and emits the Sky update.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,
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
			"edits": [],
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
		CustomEditorDocumentState::Struct as CustomEditorDocumentState,
		CustomEditorPhase::Enum as CustomEditorPhase,
	},
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
