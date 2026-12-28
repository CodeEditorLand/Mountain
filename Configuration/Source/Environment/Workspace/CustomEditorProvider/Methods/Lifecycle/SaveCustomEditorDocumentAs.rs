//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Lifecycle::SaveCustomEditorDocumentAs: leaf

impl MountainEnvironment {

	/// Saves a custom document to a new resource through `$onSaveAs`.
	pub async fn SaveCustomEditorDocumentAs(
		&self,

		ViewType:String,

		ResourceURI:Url,

		TargetURI:Url,
	) -> Result<Value, Error_Common::Enum> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, None)?;

		if TargetURI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"TargetURI".to_string(),
				Reason:"TargetURI cannot be empty".to_string(),
			});
		}

		let Resource = ResourceURI.to_string();

		let Target = TargetURI.to_string();

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let run_time = self.CustomEditorRunTime();

		let Result = ProxyCustomEditor(
			&run_time,

			&Sidecar,

			"onSaveAs",

			json!([
				json!({ "external": Resource }),

				ViewType.clone(),

				json!({ "external": Target }),

				0
			]),

			30_000,
		)
		.await
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		if let Some(State) = NoteCustomEditorSaved(
			&self.ApplicationHandle,

			&ViewType,

			&Resource,

			Some(&Target),
		) {
			#[cfg(not(feature = "ReactorDiagnostics"))]
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource);

			#[cfg(feature = "ReactorDiagnostics")]
			self.RemoveCustomEditorDocumentMirror(&ViewType, &Resource).await;

			#[cfg(not(feature = "ReactorDiagnostics"))]
			self.MirrorCustomEditorDocument(&State);

			#[cfg(feature = "ReactorDiagnostics")]
			self.MirrorCustomEditorDocument(&State).await;
		}

		Ok(Result)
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
	Documents::NoteCustomEditorSaved::Fn as NoteCustomEditorSaved,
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
