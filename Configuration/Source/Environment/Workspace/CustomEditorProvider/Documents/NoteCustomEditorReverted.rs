//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorReverted: leaf

/// Records a revert and resets the edit cursor to the save point.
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

			State.Phase = CustomEditorPhase::Reverted;

			State.Dirty = false;

			if State.SavePoint < 0 {
				State.Edits.clear();

				State.CurrentEditIndex = -1;
			} else {
				State.Edits.truncate((State.SavePoint + 1) as usize);

				State.CurrentEditIndex = State.SavePoint;
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://editor/apply-text-edits",
		json!({
			"dirty": State.Dirty,
			"edits": [],
			"phase": State.Phase.AsStr(),
			"reverted": true,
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
use super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::State::WithDocuments::Fn as WithDocuments;
use super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
use super::super::Operations::NewDocumentState::Fn as NewDocumentState;
use super::super::Operations::EmitSky::Fn as EmitSky;
