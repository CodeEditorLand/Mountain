//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::CaptureCustomTextEditorViewState: leaf

impl MountainEnvironment {

	/// Captures the navigation view state through
	/// `$captureCustomTextEditorViewState`.
	pub async fn CaptureCustomTextEditorViewState(
		&self,

		Handle:String,

		StateID:u32,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),

			&LookupSidecarForHandle(&Handle),

			"captureCustomTextEditorViewState",

			json!([Handle, StateID]),

			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })?;

		let _ = NoteCustomEditorNavigation(
			&Handle,

			CustomEditorNavigationChange::ViewStateCaptured(StateID),
		);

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
	Documents::NoteCustomEditorNavigation::Fn as NoteCustomEditorNavigation,
	Operations::ProxyCustomEditor::Fn as ProxyCustomEditor,
	State::LookupSidecarForHandle::Fn as LookupSidecarForHandle,
	Types::CustomEditorNavigationState::Change as CustomEditorNavigationChange,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
