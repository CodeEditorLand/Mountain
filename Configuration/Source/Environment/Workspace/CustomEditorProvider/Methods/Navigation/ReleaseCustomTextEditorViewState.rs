//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::ReleaseCustomTextEditorViewState: leaf

impl MountainEnvironment {

	/// Releases a navigation view state through
	/// `$releaseCustomTextEditorViewState`.
	pub async fn ReleaseCustomTextEditorViewState(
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

		{
			let Eliminated:Arc<dyn IPC::Provider::Trait> = self.Require();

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
	State::LookupSidecarForHandle::Fn as LookupSidecarForHandle,
	Types::CustomEditorNavigationState::Change as CustomEditorNavigationChange,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
