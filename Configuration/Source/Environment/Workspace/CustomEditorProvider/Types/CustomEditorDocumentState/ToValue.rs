//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorDocumentState::ToValue: leaf

impl CustomEditorDocumentState {

	/// Serializes the state for diagnostics and Sky payloads.
	pub fn ToValue(&self) -> Value {
		json!({
			"backupIdentifier": self.BackupIdentifier,
			"currentEditIndex": self.CurrentEditIndex,
			"dirty": self.Dirty,
			"edits": self.Edits.iter().map(|Edit| json!({
				"at": Edit.At,
				"editID": Edit.EditID,
				"label": Edit.Label,
			})).collect::<Vec<Value>>(),
			"handle": self.Handle,
			"initData": self.InitData,
			"isEditable": self.IsEditable,
			"navigation": self.Navigation.ToValue(),
			"outline": self.Outline,
			"phase": self.Phase.AsStr(),
			"position": self.Position,
			"resource": self.Resource,
			"savePoint": self.SavePoint,
			"selection": self.Selection,
			"sidecar": self.Sidecar,
			"viewType": self.ViewType,
			"webviewLive": self.WebviewLive,
		})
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

use super::{
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	Struct as CustomEditorDocumentState,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
