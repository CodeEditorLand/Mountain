//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::NewDocumentState: builds a fresh `ResourceOpened` state for one document

/// Builds a fresh `ResourceOpened` state for one document.
pub(crate) fn Fn(
	ViewType: &str,

	Resource: &str,

	Sidecar: &str,

	IsEditable: bool,
) -> CustomEditorDocumentState {
	CustomEditorDocumentState {
		BackupIdentifier: None,

		CurrentEditIndex: -1,

		Dirty: false,

		Edits: Vec::new(),

		Handle: None,

		InitData: json!({
			"active": false,
			"contentOptions": {},
			"options": {},
			"title": "",
		}),

		IsEditable,

		Navigation: CustomEditorNavigationState::default(),

		Outline: None,

		Phase: CustomEditorPhase::ResourceOpened,

		Position: 0,

		Resource: Resource.to_string(),

		SavePoint: -1,

		Selection: None,

		Sidecar: Sidecar.to_string(),

		ViewType: ViewType.to_string(),

		WebviewLive: false,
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::{
		CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
		CustomEditorNavigationState::TypesCustomEditorNavigationState as CustomEditorNavigationState,
		CustomEditorPhase::TypesCustomEditorPhase as CustomEditorPhase,
	},
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
