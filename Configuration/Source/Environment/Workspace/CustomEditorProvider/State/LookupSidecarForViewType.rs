//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::LookupSidecarForViewType: return the sidecar identifier for a registered ViewType, or `"cocoon-main"` as the canonical fallback

/// Return the sidecar identifier for a registered ViewType, or
/// `"cocoon-main"` as the canonical fallback.
pub fn Fn(ViewType: &str) -> String {
	GetRegistry()
		.get_cloned(ViewType)
		.unwrap_or_else(|| "cocoon-main".to_string())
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
	super::super::super::MountainEnvironment::MountainEnvironment,
	Registry::GetRegistry::Fn as GetRegistry,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
