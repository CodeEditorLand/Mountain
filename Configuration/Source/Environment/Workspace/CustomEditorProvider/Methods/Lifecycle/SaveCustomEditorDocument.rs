//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::SaveCustomEditorDocument: saves a custom document through the vanilla `$onSave`

impl MountainEnvironment {
	/// Saves a custom document through the vanilla `$onSave`.
	pub async fn SaveCustomEditorDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,
	) -> Result<(), Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&Sidecar,
			"onSave",
			json!([json!({ "external": Resource }), ViewType.clone(), 0]),
			30_000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		if let Some(State) = NoteCustomEditorSaved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			None,
		) {
			#[cfg(not(feature = "ReactorDiagnostics"))]
			self.MirrorCustomEditorDocument(&State);

			#[cfg(feature = "ReactorDiagnostics")]
			self.MirrorCustomEditorDocument(&State).await;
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
	Documents::NoteCustomEditorSaved::Fn as NoteCustomEditorSaved,
	Operations::{
		ProxyCustomEditor::Fn as ProxyCustomEditor,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
