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

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		IPCProvider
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
			self.MirrorCustomEditorDocument(&State);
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
use super::super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::super::State::LookupSidecarForViewType::Fn as LookupSidecarForViewType;
use super::super::super::super::Operations::ValidateCustomEditorCall::Fn as ValidateCustomEditorCall;
use super::super::super::super::Documents::NoteCustomEditorResolved::Fn as NoteCustomEditorResolved;
use super::super::super::super::Operations::NormalizeCustomEditorInitData::Fn as NormalizeCustomEditorInitData;
