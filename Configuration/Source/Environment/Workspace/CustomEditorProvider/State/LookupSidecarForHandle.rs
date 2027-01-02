//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::LookupSidecarForHandle: return the sidecar of the live custom-editor document bound to `Handle`, or `"cocoon-main"` when no document currently holds that handle

/// Return the sidecar of the live custom-editor document bound to `Handle`,
/// or `"cocoon-main"` when no document currently holds that handle.
pub fn Fn(Handle: &str) -> String {
	WithDocuments(|Documents| {
		Documents.range_cloned::<String, _>(..).find_map(|(_, State)| {
			(State.Handle.as_deref() == Some(Handle))
				.then(|| State.Sidecar.clone())
		})
	})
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

use super::{
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	WithDocuments::Fn as WithDocuments,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
