//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::ResolveCustomEditorDetailed: leaf

impl MountainEnvironment {

	/// Resolves a custom editor with vanilla init data and position.
	pub async fn ResolveCustomEditorDetailed(
		&self,

		ViewType:String,

		ResourceURI:Url,

		WebviewPanelHandle:String,

		InitData:Value,

		Position:u32,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(
			&ViewType,

			&ResourceURI,

			Some(&WebviewPanelHandle),
		)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let Init = NormalizeCustomEditorInitData(InitData);

		{
			let Eliminated:Arc<dyn IPC::Provider::Trait> = self.Require();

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
	Documents::NoteCustomEditorResolved::Fn as NoteCustomEditorResolved,
	Operations::{
		NormalizeCustomEditorInitData::Fn as NormalizeCustomEditorInitData,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
