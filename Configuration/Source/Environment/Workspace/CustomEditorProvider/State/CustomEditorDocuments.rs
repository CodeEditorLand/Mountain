//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::CustomEditorDocuments: leaf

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
/// Process-global custom-editor document state keyed by `<viewType>|<uri>`.
pub(in crate::Environment::Workspace::CustomEditorProvider) static Const:OnceLock<
	Mutex<BBTreeMap<String, CustomEditorDocumentState>>,
> = OnceLock::new();
