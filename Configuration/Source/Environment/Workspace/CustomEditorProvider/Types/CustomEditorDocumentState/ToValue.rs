//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorDocumentState::ToValue: serializes the state for diagnostics and Sky payloads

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

use super::{
	super::super::super::super::MountainEnvironment::MountainEnvironment,
	TypesCustomEditorDocumentState as CustomEditorDocumentState,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
