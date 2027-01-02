//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::RevealCustomTextEditorRange: reveals a range through `$revealCustomTextEditorRange`

impl MountainEnvironment {
	/// Reveals a range through `$revealCustomTextEditorRange`.
	pub async fn RevealCustomTextEditorRange(
		&self,

		Handle: String,

		Range: Value,

		Selection: Value,

		PreserveFocus: bool,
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
			"revealCustomTextEditorRange",
			json!([Handle, Range, Selection, PreserveFocus, 0]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})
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
	Operations::ProxyCustomEditor::Fn as ProxyCustomEditor,
	State::LookupSidecarForHandle::Fn as LookupSidecarForHandle,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
