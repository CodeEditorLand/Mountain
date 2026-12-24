//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Edits::RedoCustomEditor: leaf

impl MountainEnvironment {
/// Sends `$redo` and records the resulting dirty state.
	pub async fn RedoCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,

		EditID:u32,

		IsDirty:bool,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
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
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorRedone(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			EditID,
			IsDirty,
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
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::State::LookupSidecarForViewType::Fn as LookupSidecarForViewType;
use super::super::super::Operations::ProxyCustomEditor::Fn as ProxyCustomEditor;
use super::super::super::Operations::ValidateCustomEditorCall::Fn as ValidateCustomEditorCall;
use super::super::super::Documents::NoteCustomEditorRedone::Fn as NoteCustomEditorRedone;
