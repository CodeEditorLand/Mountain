//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::MirrorCustomEditorDocument: mirrors one document state into `ApplicationState`

impl MountainEnvironment {
	/// Mirrors one document state into `ApplicationState`.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub(crate) fn MirrorCustomEditorDocument(
		&self,

		State: &CustomEditorDocumentState,
	) {
		if let Some(DTO) = CustomDocumentDTOOf(State) {
			self.ApplicationState.Feature.Markers.AddOrUpdateCustomDocument(
				CustomEditorDocumentKey(&State.ViewType, &State.Resource),
				DTO,
			);
		}
	}

	/// Mirrors one document state into `ApplicationState`.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: the custom-document
	/// upsert is a typed command awaited through the markers reactor.
	#[cfg(feature = "ReactorDiagnostics")]
	pub(crate) async fn MirrorCustomEditorDocument(
		&self,

		State: &CustomEditorDocumentState,
	) {
		if let Some(DTO) = CustomDocumentDTOOf(State) {
			self.ApplicationState
				.Feature
				.Markers
				.AddOrUpdateCustomDocument(
					CustomEditorDocumentKey(&State.ViewType, &State.Resource),
					DTO,
				)
				.await;
		}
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

use super::super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Operations::{
		CustomDocumentDTOOf::Fn as CustomDocumentDTOOf,
		CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
	},
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
