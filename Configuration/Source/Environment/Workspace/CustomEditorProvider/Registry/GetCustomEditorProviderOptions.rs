//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::GetCustomEditorProviderOptions: leaf

/// Returns the stored options for a registered provider.
pub fn Fn(ViewType:&str) -> Option<Value> {
	let Guard = ProviderOptionsRegistry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.get_cloned(ViewType)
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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::State::ProviderOptionsRegistry::Fn as ProviderOptionsRegistry;
