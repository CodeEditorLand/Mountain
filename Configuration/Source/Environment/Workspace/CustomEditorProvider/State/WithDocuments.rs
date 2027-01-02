//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::WithDocuments: runs `F` with the document registry locked

/// Runs `F` with the document registry locked.
pub(crate) fn Fn<R>(
	F: impl FnOnce(&mut BBTreeMap<String, CustomEditorDocumentState>) -> R,
) -> R {
	let mut Guard =
		DocumentRegistry().lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

	F(&mut Guard)
}

use std::sync::{Arc, Mutex, OnceLock};

use bbtree::BBTreeMap;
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
	super::{
		super::super::MountainEnvironment::MountainEnvironment,
		Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
	},
	Registry::DocumentRegistry::Fn as DocumentRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
