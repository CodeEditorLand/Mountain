//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Documents::NoteCustomEditorDocumentOpened: leaf

/// Records `ResourceOpened` and returns the new state.
pub fn Fn(
	ViewType:&str,

	Resource:&str,

	Sidecar:&str,

	IsEditable:bool,
) -> CustomEditorDocumentState {
	let Key = CustomEditorDocumentKey(ViewType, Resource);

	let State = NewDocumentState(ViewType, Resource, Sidecar, IsEditable);

	WithDocuments(|Documents| {
		let _ = Documents.insert(Key, State.clone());
	});

	State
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

use super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::State::WithDocuments::Fn as WithDocuments;
use super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
use super::super::Operations::NewDocumentState::Fn as NewDocumentState;
