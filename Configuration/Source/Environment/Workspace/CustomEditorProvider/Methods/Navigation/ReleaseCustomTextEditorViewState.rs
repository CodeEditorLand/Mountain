//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::ReleaseCustomTextEditorViewState: releases a navigation view state through `$releaseCustomTextEditorViewState`

impl MountainEnvironment {
	/// Releases a navigation view state through
	/// `$releaseCustomTextEditorViewState`.
	pub async fn ReleaseCustomTextEditorViewState(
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

		{
			let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
				self.Require();

			Eliminated
		}
		.SendNotificationToSideCar(
			LookupSidecarForHandle(&Handle),
			format!(
				"{}$releaseCustomTextEditorViewState",
				Target::Enum::ExtHostCustomEditors.GetTargetPrefix()
			),
			json!([Handle, StateID]),
		)
		.await?;

		let _ = NoteCustomEditorNavigation(
			&Handle,
			CustomEditorNavigationChange::ViewStateReleased(StateID),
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
	State::LookupSidecarForHandle::Fn as LookupSidecarForHandle,
	Types::CustomEditorNavigationState::Change as CustomEditorNavigationChange,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
