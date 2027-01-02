//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::IsCustomEditorProviderRegistered: returns whether `ViewType` has a registered custom editor provider

/// Returns whether `ViewType` has a registered custom editor provider.
pub fn Fn(ViewType: &str) -> bool {
	GetRegistry().contains_key(&ViewType.to_string())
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
	State::GetRegistry::Fn as GetRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
