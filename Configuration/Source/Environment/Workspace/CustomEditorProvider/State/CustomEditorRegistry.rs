//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::State::CustomEditorRegistry: leaf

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
/// Process-global custom editor registry: ViewType → SidecarID.
/// Populated by `RegisterCustomEditorProvider`, consumed by
/// `ResolveCustomEditor` to route the save/resolve RPC to the
/// correct extension host sidecar.
pub(in crate::Environment::Workspace::CustomEditorProvider) static Const:OnceLock<BBTreeMap<String, String>> =
	OnceLock::new();
