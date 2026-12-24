//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Registry::NoteCustomEditorProviderRegistered: leaf

/// Records provider registration and its options.
pub fn Fn(ViewType:&str, Options:Value) {
	WithProviderOptions(|Providers| {
		let _ = Providers.insert(ViewType.to_string(), Options);
	});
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

use super::super::State::WithProviderOptions::Fn as WithProviderOptions;
