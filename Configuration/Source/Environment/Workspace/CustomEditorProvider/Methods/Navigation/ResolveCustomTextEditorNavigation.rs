//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Methods::Navigation::ResolveCustomTextEditorNavigation: resolves a custom text editor's navigation controller through `$resolveCustomTextEditorNavigation`

impl MountainEnvironment {
	/// Resolves a custom text editor's navigation controller through
	/// `$resolveCustomTextEditorNavigation`.
	pub async fn ResolveCustomTextEditorNavigation(
		&self,

		ViewType: String,

		ResourceURI: Url,

		Handle: String,
	) -> Result<Value, Error_Common::ErrorCommon> {
		ValidateCustomEditorCall(&ViewType, &ResourceURI, Some(&Handle))?;

		let Sidecar = LookupSidecarForViewType(&ViewType);

		let Reply = ProxyCustomEditor(
			&self.CustomEditorRunTime(),
			&Sidecar,
			"resolveCustomTextEditorNavigation",
			json!([
				Handle,
				ViewType,
				json!({ "external": ResourceURI.to_string() }),
				0
			]),
			30_000,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError { Description: Error }
		})?;

		let _ = NoteCustomEditorNavigation(
			&Handle,
			CustomEditorNavigationChange::NavigationResolved(!matches!(
				&Reply,
				Value::Null | Value::Bool(false)
			)),
		);

		Ok(Reply)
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
	Operations::{
		ProxyCustomEditor::Fn as ProxyCustomEditor,
		ValidateCustomEditorCall::Fn as ValidateCustomEditorCall,
	},
	State::LookupSidecarForViewType::Fn as LookupSidecarForViewType,
	Types::CustomEditorNavigationState::Change as CustomEditorNavigationChange,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
