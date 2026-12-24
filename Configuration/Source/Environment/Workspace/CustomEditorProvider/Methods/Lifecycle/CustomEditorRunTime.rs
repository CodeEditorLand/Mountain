//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::CustomEditorRunTime: leaf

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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
impl MountainEnvironment {
/// Returns the current runtime handle for proxy calls.
	pub(in crate::Environment::Workspace::CustomEditorProvider) fn CustomEditorRunTime(&self) -> Arc<ApplicationRunTime> {
		self.ApplicationHandle
			.state::<Arc<ApplicationRunTime>>()
			.inner()
			.clone()
	}
}
