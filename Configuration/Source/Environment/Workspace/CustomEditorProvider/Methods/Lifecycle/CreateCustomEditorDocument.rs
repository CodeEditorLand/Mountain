//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::CreateCustomEditorDocument: opens a custom document through the vanilla `$createCustomDocument`

impl MountainEnvironment {
	/// Opens a custom document through the vanilla `$createCustomDocument`.
	pub async fn CreateCustomEditorDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,

		BackupID: Option<String>,

		UntitledDocumentData: Option<Value>,
	) -> Result<Value, Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		let Result = ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"createCustomDocument",
			json!([
				json!({ "external": Resource }),
				ViewType.clone(),
				BackupID.clone(),
				UntitledDocumentData.unwrap_or(Value::Null),
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		let State = NoteCustomEditorDocumentOpened(
			&ViewType,
			&Resource,
			&Sidecar,
			Result.get("editable").and_then(Value::as_bool).unwrap_or(false),
			BackupID,
		);

		#[cfg(not(feature = "ReactorDiagnostics"))]
		self.MirrorCustomEditorDocument(&State);

		#[cfg(feature = "ReactorDiagnostics")]
		self.MirrorCustomEditorDocument(&State).await;

		Ok(Result)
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
	Documents::NoteCustomEditorDocumentOpened::Fn as NoteCustomEditorDocumentOpened,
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
