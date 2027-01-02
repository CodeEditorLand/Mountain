//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::RestoreCustomTextEditorViewState: restores the navigation view state through `$restoreCustomTextEditorViewState`

impl MountainEnvironment {
	/// Restores the navigation view state through
	/// `$restoreCustomTextEditorViewState`.
	pub async fn RestoreCustomTextEditorViewState(
		&self,

		Handle: String,

		StateID: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		if Handle.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "WebviewPanelHandle".to_string(),
				Reason: "WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&LookupSidecarForHandle(&Handle),
			"restoreCustomTextEditorViewState",
			json!([Handle, StateID, 0]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		let _ = NoteCustomEditorNavigation(
			&Handle,
			CustomEditorNavigationChange::ViewStateRestored(StateID),
		);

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
	Documents::NoteCustomEditorNavigation::Fn as NoteCustomEditorNavigation,
	Operations::ProxyCustomEditor::Fn as ProxyCustomEditor,
	State::LookupSidecarForHandle::Fn as LookupSidecarForHandle,
	Types::CustomEditorNavigationState::Change as CustomEditorNavigationChange,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
