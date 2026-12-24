//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorSaved: leaf

/// Records a save (or save-as) and clears the dirty flag.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	ViewType:&str,

	Resource:&str,

	TargetResource:Option<&str>,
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

			State.Phase = CustomEditorPhase::Saved;

			State.Dirty = false;

			State.SavePoint = State.CurrentEditIndex;

			if let Some(Target) = TargetResource {
				if !Target.is_empty() && Target != State.Resource {
					State.Resource = Target.to_string();

					let NewKey = CustomEditorDocumentKey(ViewType, Target);

					let _ = Documents.insert(NewKey, State.clone());

					let _ = Documents.remove(&Key);

					return Some(State);
				}
			}

			let _ = Documents.insert(Key, State.clone());

			Some(State)
		})?;

	EmitSky(
		ApplicationHandle,
		"sky://customEditor/saved",
		json!({
			"resource": State.Resource,
			"targetResource": TargetResource,
			"viewType": State.ViewType,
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
