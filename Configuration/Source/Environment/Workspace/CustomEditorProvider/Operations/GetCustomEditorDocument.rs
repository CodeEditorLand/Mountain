//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::GetCustomEditorDocument: leaf

/// Returns one document state by view type and resource.
pub fn Fn(ViewType:&str, Resource:&str) -> Option<CustomEditorDocumentState> {

	let Key = CustomEditorDocumentKey(ViewType, Resource);

	WithDocuments(|Documents| Documents.get_cloned(&Key))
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

use super::{
	super::super::{
		super::super::MountainEnvironment::MountainEnvironment,
		State::WithDocuments::Fn as WithDocuments,
		Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState,
	},
	CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
