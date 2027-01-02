//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorSaved: records a save (or save-as) and clears the dirty flag

/// Records a save (or save-as) and clears the dirty flag.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle<tauri::Wry>,

	ViewType: &str,

	Resource: &str,

	TargetResource: Option<&str>,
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

					let _ = Documents.insert(
						CustomEditorDocumentKey(ViewType, Target),
						State.clone(),
					);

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
