//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Edits::RedoCustomEditor: sends `$redo` and records the resulting dirty state

impl MountainEnvironment {
	/// Sends `$redo` and records the resulting dirty state.
	pub async fn RedoCustomEditor(
		&self,

		ViewType: String,

		ResourceURI: Url,

		EditID: u32,

		IsDirty: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&Sidecar,
			"redo",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				EditID,
				IsDirty
			]),
			30_000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		if let Some(State) = NoteCustomEditorRedone(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			EditID,
			IsDirty,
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Documents::NoteCustomEditorRedone::Fn as NoteCustomEditorRedone,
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
