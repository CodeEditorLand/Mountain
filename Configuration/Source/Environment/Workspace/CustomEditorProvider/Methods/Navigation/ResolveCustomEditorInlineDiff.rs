//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::ResolveCustomEditorInlineDiff: resolves an inline custom-editor diff through `$resolveCustomEditorInlineDiff`

impl MountainEnvironment {
	/// Resolves an inline custom-editor diff through
	/// `$resolveCustomEditorInlineDiff`.
	pub async fn ResolveCustomEditorInlineDiff(
		&self,

		ViewType: String,

		OriginalResource: Url,

		ModifiedResource: Url,

		Handle: String,

		InitData: Value,

		Position: u32,
	) -> Result<Value, Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &OriginalResource, Some(&Handle))?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&Sidecar,
			"resolveCustomEditorInlineDiff",
			json!([
				json!({ "external": OriginalResource.to_string() }),
				json!({ "external": ModifiedResource.to_string() }),
				Handle,
				ViewType,
				NormalizeCustomEditorInitData(InitData),
				Position,
				0
			]),
			30_000,
		)
		.await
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
	Operations::{
		NormalizeCustomEditorInitData::Fn as NormalizeCustomEditorInitData,
		ProxyCustomEditor::Fn as ProxyCustomEditor,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
