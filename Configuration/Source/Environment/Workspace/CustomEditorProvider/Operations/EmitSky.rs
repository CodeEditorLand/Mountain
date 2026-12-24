//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::EmitSky: leaf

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
/// Emits one Sky event, logging (but not propagating) a failure.
pub(in crate::Environment::Workspace::CustomEditorProvider) fn Fn(
	ApplicationHandle:&tauri::AppHandle<tauri::Wry>,

	Channel:&str,

	Payload:Value,
) {
	if let Err(Error) = ApplicationHandle.emit(Channel, Payload) {
		dev_log!(
			"extensions",
			"warn: [CustomEditorProvider] emit {} failed: {}",
			Channel,
			Error
		);
	}
}
