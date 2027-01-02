//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase::AsStr: returns the wire name used in Sky event payloads and state snapshots

impl CustomEditorPhase {
	/// Returns the wire name used in Sky event payloads and state snapshots.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::ResourceOpened => "ResourceOpened",

			Self::Resolved => "Resolved",

			Self::Edited => "Edited",

			Self::Saved => "Saved",

			Self::Reverted => "Reverted",

			Self::Undone => "Undone",

			Self::Redone => "Redone",

			Self::Disposed => "Disposed",
		}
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
	TypesCustomEditorPhase as CustomEditorPhase,
};
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
