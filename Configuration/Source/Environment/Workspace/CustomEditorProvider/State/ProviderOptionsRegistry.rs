//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::ProviderOptionsRegistry: leaf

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

use super::super::Registry::CustomEditorProviderOptions::Const as CustomEditorProviderOptions;
/// Returns the provider-options registry, initializing it on first use.
pub(in crate::Environment::Workspace::CustomEditorProvider) fn Fn() -> &'static Mutex<BBTreeMap<String, Value>> {
	CustomEditorProviderOptions.get_or_init(|| Mutex::new(BBTreeMap::new()))
}
