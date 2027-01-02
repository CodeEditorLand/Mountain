//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::CustomEditorRunTime: returns the current runtime handle for proxy calls

impl MountainEnvironment {
	/// Returns the current runtime handle for proxy calls.
	pub(crate) fn CustomEditorRunTime(&self) -> Arc<ApplicationRunTime> {
		self.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone()
	}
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

use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
