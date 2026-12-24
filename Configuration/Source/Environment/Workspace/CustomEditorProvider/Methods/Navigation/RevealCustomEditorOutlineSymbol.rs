//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::RevealCustomEditorOutlineSymbol: leaf

impl MountainEnvironment {
/// Reveals a custom-editor outline symbol through
	/// `$revealCustomEditorOutlineSymbol`.
	pub async fn RevealCustomEditorOutlineSymbol(
		&self,

		Handle:String,

		Version:u32,

		Symbol:u32,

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
			"revealCustomEditorOutlineSymbol",
			json!([Handle, Version, Symbol, PreserveFocus]),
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
