//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::GetCustomEditorDocumentByHandle: returns the document state owning a live webview handle

/// Returns the document state owning a live webview handle.
pub fn Fn(Handle: &str) -> Option<CustomEditorDocumentState> {
	WithDocuments(|Documents| {
		let Entries: Vec<(String, CustomEditorDocumentState)> =
			Documents.range_cloned::<String, _>(..).collect();

		Entries
			.into_iter()
			.map(|(_, State)| State)
			.find(|State| State.Handle.as_deref() == Some(Handle))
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
