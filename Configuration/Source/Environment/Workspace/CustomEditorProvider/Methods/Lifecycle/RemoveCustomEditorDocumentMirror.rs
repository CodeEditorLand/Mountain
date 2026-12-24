//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::RemoveCustomEditorDocumentMirror: leaf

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

use super::super::super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
impl MountainEnvironment {
/// Removes one mirrored document DTO.
	pub(in crate::Environment::Workspace::CustomEditorProvider) fn RemoveCustomEditorDocumentMirror(&self, ViewType:&str, Resource:&str) {
		self.ApplicationState
			.Feature
			.Markers
			.RemoveCustomDocument(&CustomEditorDocumentKey(ViewType, Resource));
	}
}
