//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::GetCustomEditorDocuments: returns every document state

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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	State::WithDocuments::Fn as WithDocuments,
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
