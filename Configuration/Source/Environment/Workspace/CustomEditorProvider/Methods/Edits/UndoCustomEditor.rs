//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Edits::UndoCustomEditor: leaf

impl MountainEnvironment {

	/// Sends `$undo` and records the resulting dirty state.
	pub async fn UndoCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,

		EditID:u32,

		IsDirty:bool,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),

			&Sidecar,

			"undo",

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

		if let Some(State) = NoteCustomEditorUndone(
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Documents::NoteCustomEditorUndone::Fn as NoteCustomEditorUndone,
	Operations::{
		ProxyCustomEditor::Fn as ProxyCustomEditor,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
