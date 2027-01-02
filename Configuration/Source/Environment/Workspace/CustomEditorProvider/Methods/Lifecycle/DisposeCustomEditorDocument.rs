//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::DisposeCustomEditorDocument: disposes a custom document and its live webview panel

impl MountainEnvironment {
	/// Disposes a custom document and its live webview panel.
	pub async fn DisposeCustomEditorDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ViewType.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ViewType".to_string(),
				Reason: "ViewType cannot be empty".to_string(),
			});
		}

		if ResourceURI.as_str().is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ResourceURI".to_string(),
				Reason: "ResourceURI cannot be empty".to_string(),
			});
		}

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		{
			let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
				self.Require();

			Eliminated
		}
		.SendNotificationToSideCar(
			Sidecar,
			format!(
				"{}$disposeCustomDocument",
				Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
			),
			json!([json!({ "external": Resource }), ViewType.clone()]),
		)
		.await?;

		if let Some(State) = NoteCustomEditorDisposed(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
		) {
			#[cfg(not(feature = "ReactorDiagnostics"))]
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource);

			#[cfg(feature = "ReactorDiagnostics")]
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource).await;

			let _ = State;
		}

		Ok(())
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
	Documents::NoteCustomEditorDisposed::Fn as NoteCustomEditorDisposed,
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
