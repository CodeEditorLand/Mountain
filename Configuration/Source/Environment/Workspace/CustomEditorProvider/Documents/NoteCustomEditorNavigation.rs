//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorNavigation: applies one navigation/view-state transition to the document owning `Handle`

/// Applies one navigation/view-state transition to the document owning
/// `Handle`.
pub fn Fn(
	Handle: &str,

	Change: CustomEditorNavigationChange,
) -> Option<CustomEditorDocumentState> {
	WithDocuments(|Documents| -> Option<CustomEditorDocumentState> {
		let Entries: Vec<(String, CustomEditorDocumentState)> =
			Documents.range_cloned::<String, _>(..).collect();

		for (Key, mut State) in Entries {
			if State.Handle.as_deref() != Some(Handle) {
				continue;
			}

			State.Navigation.Apply(Change);

			let _ = Documents.insert(Key, State.clone());

			return Some(State);
		}

		None
	})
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
	State::WithDocuments::Fn as WithDocuments,
	Types::{
		CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
		CustomEditorNavigationState::Change as CustomEditorNavigationChange,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
