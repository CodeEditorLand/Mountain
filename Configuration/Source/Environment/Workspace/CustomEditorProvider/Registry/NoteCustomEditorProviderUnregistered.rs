//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::NoteCustomEditorProviderUnregistered: records provider unregistration

/// Records provider unregistration.
pub fn Fn(ViewType: &str) {
	WithProviderOptions(|Providers| {
		let _ = Providers.remove(&ViewType.to_string());
	});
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
	State::WithProviderOptions::Fn as WithProviderOptions,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
