//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::ValidateCustomEditorCall: validates the common custom-editor reverse-call arguments

/// Validates the common custom-editor reverse-call arguments.
pub(crate) fn Fn(
	ViewType: &str,

	ResourceURI: &Url,

	Handle: Option<&str>,
) -> Result<(), Error_Common::ErrorCommon> {
	if ViewType.is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "ViewType".to_string(),
			Reason: "ViewType cannot be empty".to_string(),
		});
	}

	if ResourceURI.as_str().is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "ResourceURI".to_string(),
			Reason: "ResourceURI cannot be empty".to_string(),
		});
	}

	if let Some(Handle) = Handle {
		if Handle.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "WebviewPanelHandle".to_string(),
				Reason: "WebviewPanelHandle cannot be empty".to_string(),
			});
		}
	}

	if !IsCustomEditorProviderRegistered(ViewType) {
		return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
			FeatureName: format!("customEditor:{}", ViewType),
		});
	}

	Ok(())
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Registry::IsCustomEditorProviderRegistered::Fn as IsCustomEditorProviderRegistered,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
