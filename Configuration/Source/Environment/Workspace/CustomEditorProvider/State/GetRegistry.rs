//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::GetRegistry: returns the process-wide custom editor registry, initializing it on first use

/// Returns the process-wide custom editor registry, initializing it on first
/// use.
pub(crate) fn Fn() -> &'static BBTreeMap<String, String> {
	CustomEditorRegistry.get_or_init(BBTreeMap::new)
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
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	CustomEditorRegistry::Const as CustomEditorRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
