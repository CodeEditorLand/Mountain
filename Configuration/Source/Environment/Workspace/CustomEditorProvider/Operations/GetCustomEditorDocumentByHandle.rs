//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::GetCustomEditorDocumentByHandle: leaf

/// Returns the document state owning a live webview handle.
pub fn Fn(
	Handle:&str,
) -> Option<CustomEditorDocumentState> {
	WithDocuments(|Documents| {
		let Entries:Vec<(String, CustomEditorDocumentState)> =
			Documents.range_cloned::<String, _>(..).collect();

		Entries
			.into_iter()
			.map(|(_, State)| State)
			.find(|State| State.Handle.as_deref() == Some(Handle))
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
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::super::State::WithDocuments::Fn as WithDocuments;
