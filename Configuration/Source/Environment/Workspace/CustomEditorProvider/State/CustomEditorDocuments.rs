//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::CustomEditorDocuments: process-global custom-editor document state keyed by `<viewType>|<uri>`

/// Process-global custom-editor document state keyed by `<viewType>|<uri>`.
pub(crate) static Const: OnceLock<
	Mutex<BBTreeMap<String, CustomEditorDocumentState>>,
> = OnceLock::new();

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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
