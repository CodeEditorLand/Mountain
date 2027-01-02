//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::GetCustomEditorProviderOptions: returns the stored options for a registered provider

/// Returns the stored options for a registered provider.
pub fn Fn(ViewType: &str) -> Option<Value> {
	let Guard = ProviderOptionsRegistry()
		.lock()
		.unwrap_or_else(Hosted::Poison::Recover::Fn);

	Guard.get_cloned(ViewType)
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	State::ProviderOptionsRegistry::Fn as ProviderOptionsRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
