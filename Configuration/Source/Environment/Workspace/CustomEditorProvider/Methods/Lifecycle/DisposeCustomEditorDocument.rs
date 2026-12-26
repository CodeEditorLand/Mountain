//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::DisposeCustomEditorDocument: leaf

impl MountainEnvironment {

	/// Disposes a custom document and its live webview panel.
	pub async fn DisposeCustomEditorDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
		if ViewType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ViewType".to_string(),
				Reason:"ViewType cannot be empty".to_string(),
			});
		}

		if ResourceURI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ResourceURI".to_string(),
				Reason:"ResourceURI cannot be empty".to_string(),
			});
		}

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		{
			let Eliminated:Arc<dyn IPC::Provider::Trait> = self.Require();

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

use super::super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Documents::NoteCustomEditorDisposed::Fn as NoteCustomEditorDisposed,
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
