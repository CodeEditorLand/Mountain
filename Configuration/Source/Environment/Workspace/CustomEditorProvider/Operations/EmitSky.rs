//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::EmitSky: emits one Sky event, logging (but not propagating) a failure

/// Emits one Sky event, logging (but not propagating) a failure.
pub(crate) fn Fn(
	ApplicationHandle: &tauri::AppHandle<tauri::Wry>,

	Channel: &str,

	Payload: Value,
) {
	M!(ApplicationHandle.emit(Channel, Payload) |> Best_Effort(|Error| dev_log!(
		"extensions",

		"warn: [CustomEditorProvider] emit {} failed: {}",

		Channel,

		Error
	)));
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

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
