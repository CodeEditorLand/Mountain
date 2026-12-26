//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase::AsStr: leaf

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
	Enum as CustomEditorPhase,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
