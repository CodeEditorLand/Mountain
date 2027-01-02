//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorDocumentOpened: records `ResourceOpened` (with the restore backup id when opening from a backup) and returns the new state

/// Records `ResourceOpened` (with the restore backup id when opening from a
/// backup) and returns the new state.
pub fn Fn(
	ViewType: &str,

	Resource: &str,

	Sidecar: &str,

	IsEditable: bool,

	BackupID: Option<String>,
) -> CustomEditorDocumentState {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let mut State = NewDocumentState(ViewType, Resource, Sidecar, IsEditable);

	State.BackupIdentifier = BackupID;

	WithDocuments(|Documents| {
		let _ = Documents.insert(Key, State.clone());
	});

	State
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
		NewDocumentState::Fn as NewDocumentState,
	},
	State::WithDocuments::Fn as WithDocuments,
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
