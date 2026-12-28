//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::GetCustomEditorDocuments: leaf

/// Returns every document state.
pub fn Fn() -> Vec<CustomEditorDocumentState> {

	WithDocuments(|Documents| {
		Documents
			.range_cloned::<String, _>(..)
			.map(|(_, State)| State)
			.collect()
	})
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	State::WithDocuments::Fn as WithDocuments,
	Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
