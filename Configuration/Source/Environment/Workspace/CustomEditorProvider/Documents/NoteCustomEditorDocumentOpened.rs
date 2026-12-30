//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorDocumentOpened: leaf

/// Records `ResourceOpened` (with the restore backup id when opening from a backup) and returns the new state.
pub fn Fn(
	ViewType:&str,

	Resource:&str,

	Sidecar:&str,

	IsEditable:bool,

	BackupID:Option<String>,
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
		NewDocumentState::Fn as NewDocumentState,
	},
	State::WithDocuments::Fn as WithDocuments,
	Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
