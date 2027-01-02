//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::DisposeCustomEditorEdits: disposes specific edit ids through `$disposeEdits`

impl MountainEnvironment {
	/// Disposes specific edit ids through `$disposeEdits`.
	pub async fn DisposeCustomEditorEdits(
		&self,

		ViewType: String,

		ResourceURI: Url,

		EditIDs: Vec<u32>,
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
				"{}$disposeEdits",
				Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
			),
			json!([json!({ "external": Resource }), ViewType.clone(), EditIDs]),
		)
		.await?;

		let Key = CustomEditorDocumentKey(&ViewType, &Resource);

		WithDocuments(|Documents| {
			if let Some(mut State) = Documents.get_cloned(&Key) {
				State.Edits.retain(|Edit| !EditIDs.contains(&Edit.EditID));

				State.CurrentEditIndex = State.Edits.len() as i64 - 1;

				let _ = Documents.insert(Key, State);
			}
		});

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
	Operations::CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
	State::{
		LookupSidecarForViewType::Fn as LookupSidecarForViewType,
		WithDocuments::Fn as WithDocuments,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
