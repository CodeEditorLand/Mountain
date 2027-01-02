//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::NormalizeCustomEditorInitData: normalizes custom-editor init data to the vanilla panel shape

/// Normalizes custom-editor init data to the vanilla panel shape.
pub(crate) fn Fn(Value: Value) -> Value {
	let Raw = if Value.is_object() { Value } else { json!({}) };

	let mut Object = Raw.as_object().cloned().unwrap_or_default();

	let Active = Object.get("active").and_then(Value::as_bool).unwrap_or(false);

	let ContentOptions = Object
		.get("contentOptions")
		.or_else(|| Object.get("webviewOptions"))
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	let Options = Object
		.get("options")
		.or_else(|| Object.get("panelOptions"))
		.cloned()
		.filter(Value::is_object)
		.unwrap_or_else(|| json!({}));

	Object.insert("active".to_string(), json!(Active));

	Object.insert("contentOptions".to_string(), ContentOptions);

	Object.insert("options".to_string(), Options);

	if !Object.get("title").map(Value::is_string).unwrap_or(false) {
		Object.insert("title".to_string(), json!(""));
	}

	Value::Object(Object)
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
