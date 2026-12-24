//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::SaveCustomEditorDocument: leaf

impl MountainEnvironment {
/// Saves a custom document through the vanilla `$onSave`.
	pub async fn SaveCustomEditorDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Resource = ResourceURI.to_string();

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&Sidecar,
			"onSave",
			json!([json!({ "external": Resource }), ViewType.clone(), 0]),
			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorSaved(
			&self.ApplicationHandle,
			&ViewType,
			&Resource,
			None,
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
use super::super::super::super::Operations::ProxyCustomEditor::Fn as ProxyCustomEditor;
use super::super::super::super::Operations::ValidateCustomEditorCall::Fn as ValidateCustomEditorCall;
use super::super::super::super::Documents::NoteCustomEditorSaved::Fn as NoteCustomEditorSaved;
