//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::CustomDocumentDTOOf: builds the `CustomDocumentStateDTO` mirrored into `ApplicationState`

/// Builds the `CustomDocumentStateDTO` mirrored into `ApplicationState`.
pub fn Fn(State: &CustomEditorDocumentState) -> Option<CustomDocumentStateDTO> {
	let URI = Url::parse(&State.Resource).ok()?;

	let mut DTO = CustomDocumentStateDTO::New(
		URI,
		State.ViewType.clone(),
		State.Sidecar.clone(),
		State.IsEditable,
	)
	.ok()?;

	DTO.BackupIdentifier = State.BackupIdentifier.clone();

	for Edit in &State.Edits {
		let _ = DTO.AddEdit(
			Edit.EditID,
			json!({ "at": Edit.At, "label": Edit.Label }),
		);
	}

	Some(DTO)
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
	Types::CustomEditorDocumentState::TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
