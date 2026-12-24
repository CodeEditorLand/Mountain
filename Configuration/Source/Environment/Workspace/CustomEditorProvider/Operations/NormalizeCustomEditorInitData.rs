//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::NormalizeCustomEditorInitData: leaf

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
/// Normalizes custom-editor init data to the vanilla panel shape.
pub(in crate::Environment::Workspace::CustomEditorProvider) fn Fn(Value:Value) -> Value {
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
