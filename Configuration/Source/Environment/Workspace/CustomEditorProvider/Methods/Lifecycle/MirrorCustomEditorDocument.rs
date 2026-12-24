//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::MirrorCustomEditorDocument: leaf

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

use super::super::super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
use super::super::super::super::Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey;
use super::super::super::super::Operations::CustomDocumentDTOOf::Fn as CustomDocumentDTOOf;
impl MountainEnvironment {
/// Mirrors one document state into `ApplicationState`.
	pub(in crate::Environment::Workspace::CustomEditorProvider) fn MirrorCustomEditorDocument(&self, State:&CustomEditorDocumentState) {
		if let Some(DTO) = CustomDocumentDTOOf(State) {
			self.ApplicationState.Feature.Markers.AddOrUpdateCustomDocument(
				CustomEditorDocumentKey(&State.ViewType, &State.Resource),
				DTO,
			);
		}
	}
}
