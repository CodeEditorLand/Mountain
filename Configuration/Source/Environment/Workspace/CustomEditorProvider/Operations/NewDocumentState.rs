//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::NewDocumentState: leaf

/// Builds a fresh `ResourceOpened` state for one document.
pub(crate) fn Fn(
	ViewType:&str,

	Resource:&str,

	Sidecar:&str,

	IsEditable:bool,
) -> CustomEditorDocumentState {

	CustomEditorDocumentState {
		BackupIdentifier:None,

		CurrentEditIndex:-1,

		Dirty:false,

		Edits:Vec::new(),

		Handle:None,

		InitData:json!({
			"active": false,
			"contentOptions": {},
			"options": {},
			"title": "",
		}),

		IsEditable,

		Navigation:CustomEditorNavigationState::default(),

		Outline:None,

		Phase:CustomEditorPhase::ResourceOpened,

		Position:0,

		Resource:Resource.to_string(),

		SavePoint:-1,

		Selection:None,

		Sidecar:Sidecar.to_string(),

		ViewType:ViewType.to_string(),

		WebviewLive:false,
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

use super::super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Types::{
		CustomEditorDocumentState::Struct as CustomEditorDocumentState,
		CustomEditorNavigationState::Struct as CustomEditorNavigationState,
		CustomEditorPhase::Enum as CustomEditorPhase,
	},
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
