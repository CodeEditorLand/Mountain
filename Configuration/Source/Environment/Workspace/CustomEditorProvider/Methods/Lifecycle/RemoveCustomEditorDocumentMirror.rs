//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::RemoveCustomEditorDocumentMirror: removes one mirrored document DTO

impl MountainEnvironment {
	/// Removes one mirrored document DTO.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub(crate) fn RemoveCustomEditorDocumentMirror(
		&self,

		ViewType: &str,

		Resource: &str,
	) {
		self.ApplicationState
			.Feature
			.Markers
			.RemoveCustomDocument(&CustomEditorDocumentKey(ViewType, Resource));
	}

	/// Removes one mirrored document DTO.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: the custom-document
	/// removal is a typed command awaited through the markers reactor.
	#[cfg(feature = "ReactorDiagnostics")]
	pub(crate) async fn RemoveCustomEditorDocumentMirror(
		&self,

		ViewType: &str,

		Resource: &str,
	) {
		self.ApplicationState
			.Feature
			.Markers
			.RemoveCustomDocument(&CustomEditorDocumentKey(ViewType, Resource))
			.await;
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
	Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
