//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::CustomDocumentDTOOf: leaf

/// Builds the `CustomDocumentStateDTO` mirrored into `ApplicationState`.
pub fn Fn(
	State:&CustomEditorDocumentState,
) -> Option<CustomDocumentStateDTO> {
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

use super::super::super::Types::CustomEditorDocumentState::Struct as CustomEditorDocumentState;
