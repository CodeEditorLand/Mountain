//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::BackupCustomEditorDocument: backs up a custom document through the vanilla `$backup` and records the returned backup id in the document state

impl MountainEnvironment {
	/// Backs up a custom document through the vanilla `$backup` and records the
	/// returned backup id in the document state.
	pub async fn BackupCustomEditorDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,
	) -> Result<Value, Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let Reply = ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&Sidecar,
			"backup",
			json!([json!({ "external": Resource }), ViewType.clone(), 0]),
			30_000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		if let Some(BackupID) = Reply.as_str() {
			let Key = CustomEditorDocumentKey(&ViewType, &Resource);

			let Updated = WithDocuments(|Documents| {
				Documents.get_cloned(&Key).map(|mut State| {
					State.BackupIdentifier = Some(BackupID.to_string());

					let _ = Documents.insert(Key.clone(), State.clone());

					State
				})
			});

			if let Some(State) = Updated {
				#[cfg(not(feature = "ReactorDiagnostics"))]
				self.MirrorCustomEditorDocument(&State);

				#[cfg(feature = "ReactorDiagnostics")]
				self.MirrorCustomEditorDocument(&State).await;
			}
		}

		Ok(Reply)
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
		CustomEditorDocumentKey::Fn as CustomEditorDocumentKey,
		ProxyCustomEditor::Fn as ProxyCustomEditor,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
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
