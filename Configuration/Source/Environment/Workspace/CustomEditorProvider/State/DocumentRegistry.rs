//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::DocumentRegistry: returns the document state registry, initializing it on first use

/// Returns the document state registry, initializing it on first use.
pub(crate) fn Fn()
-> &'static Mutex<BBTreeMap<String, CustomEditorDocumentState>> {
	CustomEditorDocuments.get_or_init(|| Mutex::new(BBTreeMap::new()))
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

use super::{
	super::super::{
		super::super::MountainEnvironment::MountainEnvironment,
		Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
	},
	CustomEditorDocuments::Const as CustomEditorDocuments,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
