//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::NoteCustomEditorProviderRegistered: records provider registration and its options

/// Records provider registration and its options.
pub fn Fn(ViewType: &str, Options: Value) {
	WithProviderOptions(|Providers| {
		let _ = Providers.insert(ViewType.to_string(), Options);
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
