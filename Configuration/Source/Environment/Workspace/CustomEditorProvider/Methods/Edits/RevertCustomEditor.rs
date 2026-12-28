//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Edits::RevertCustomEditor: leaf

impl MountainEnvironment {

	/// Sends `$revert` and resets the document state.
	pub async fn RevertCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),

			&Sidecar,

			"revert",

			json!([json!({ "external": Resource }), ViewType.clone(), 0]),

			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorReverted(
			&self.ApplicationHandle,

			&ViewType,

			&Resource,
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
	Documents::NoteCustomEditorReverted::Fn as NoteCustomEditorReverted,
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
