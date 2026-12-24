//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::ValidateCustomEditorCall: leaf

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
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::super::Registry::IsCustomEditorProviderRegistered::Fn as IsCustomEditorProviderRegistered;
/// Validates the common custom-editor reverse-call arguments.
pub(in crate::Environment::Workspace::CustomEditorProvider) fn Fn(
	ViewType:&str,

	ResourceURI:&Url,

	Handle:Option<&str>,
) -> Result<(), Error_Common::Enum> {
	if ViewType.is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"ViewType".to_string(),
			Reason:"ViewType cannot be empty".to_string(),
		});
	}

	if ResourceURI.as_str().is_empty() {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"ResourceURI".to_string(),
			Reason:"ResourceURI cannot be empty".to_string(),
		});
	}

	if let Some(Handle) = Handle {
		if Handle.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"WebviewPanelHandle".to_string(),
				Reason:"WebviewPanelHandle cannot be empty".to_string(),
			});
		}
	}

	if !IsCustomEditorProviderRegistered(ViewType) {
		return Err(Error_Common::Enum::FeatureNotAvailable {
			FeatureName:format!("customEditor:{}", ViewType),
		});
	}

	Ok(())
}
