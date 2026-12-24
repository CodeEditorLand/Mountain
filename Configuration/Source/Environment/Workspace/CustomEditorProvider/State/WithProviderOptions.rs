//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::WithProviderOptions: leaf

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

use super::ProviderOptionsRegistry::Fn as ProviderOptionsRegistry;
/// Runs `F` with the provider-options registry locked.
pub(in crate::Environment::Workspace::CustomEditorProvider) fn Fn<R>(
	F:impl FnOnce(&mut BBTreeMap<String, Value>) -> R,
) -> R {
	let mut Guard = ProviderOptionsRegistry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	F(&mut Guard)
}
