//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::RevealCustomTextEditorRange: leaf

impl MountainEnvironment {
/// Reveals a range through `$revealCustomTextEditorRange`.
	pub async fn RevealCustomTextEditorRange(
		&self,

		Handle:String,

		Range:Value,

		Selection:Value,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}

		let run_time = self.CustomEditorRunTime();

		ProxyCustomEditor(
			&run_time,
			&LookupSidecarForHandle(&Handle),
			"revealCustomTextEditorRange",
			json!([Handle, Range, Selection, PreserveFocus, 0]),
			30_000,
		)
		.await
		.map(|_| ())
		.map_err(|Error| Error_Common::Enum::IPCError { Description:Error })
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

use super::super::super::super::State::LookupSidecarForHandle::Fn as LookupSidecarForHandle;
use super::super::super::super::Operations::ProxyCustomEditor::Fn as ProxyCustomEditor;
