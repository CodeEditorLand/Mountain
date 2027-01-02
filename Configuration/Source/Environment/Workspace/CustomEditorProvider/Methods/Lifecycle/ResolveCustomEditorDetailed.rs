//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::ResolveCustomEditorDetailed: resolves a custom editor with vanilla init data and position

impl MountainEnvironment {
	/// Resolves a custom editor with vanilla init data and position.
	pub async fn ResolveCustomEditorDetailed(
		&self,

		ViewType: String,

		ResourceURI: Url,

		WebviewPanelHandle: String,

		InitData: Value,

		Position: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(
			&ViewType,
			&ResourceURI,
			Some(&WebviewPanelHandle),
		)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let Init = NormalizeCustomEditorInitData(InitData);

		{
			let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
				self.Require();

			Eliminated
		}
		.SendNotificationToSideCar(
			Sidecar,
			format!(
				"{}$resolveCustomEditor",
				Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
			),
			json!([
				json!({ "external": Resource }),
				WebviewPanelHandle.clone(),
				ViewType.clone(),
				Init.clone(),
				Position
			]),
		)
		.await?;

		if let Some(State) = NoteCustomEditorResolved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			&WebviewPanelHandle,
			Init,
			Position,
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
	Documents::NoteCustomEditorResolved::Fn as NoteCustomEditorResolved,
	Operations::{
		NormalizeCustomEditorInitData::Fn as NormalizeCustomEditorInitData,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
