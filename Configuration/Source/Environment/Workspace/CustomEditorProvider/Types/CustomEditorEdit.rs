//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorEdit: leaf

/// One edit recorded from the ext-host `$onDidEdit` relay.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Ext-host edit id (`entry.addEdit`).
	pub EditID:u32,

	/// Optional edit label from the extension.
	pub Label:String,

	/// Millisecond timestamp when Mountain observed the edit.
	pub At:u64,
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
