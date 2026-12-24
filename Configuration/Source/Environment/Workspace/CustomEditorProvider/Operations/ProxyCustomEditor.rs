//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::ProxyCustomEditor: leaf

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
/// Sends one `ExtHostCustomEditors$<method_suffix>` request to `Sidecar` and
/// returns the reply, mirroring `ProxyCocoon`'s method/error handling.
pub(in crate::Environment::Workspace::CustomEditorProvider) async fn Fn(
	run_time:&Arc<ApplicationRunTime>,

	Sidecar:&str,

	method_suffix:&str,

	params:Value,

	timeout_ms:u64,
) -> Result<Value, String> {
	let ipc:Arc<dyn IPC::Provider::Trait> = run_time.Environment.Require();

	let method = format!(
		"{}${}",
		Target::Enum::ExtHostCustomEditors.GetTargetPrefix(),
		method_suffix
	);

	M!(ipc.SendRequestToSideCar(
		Sidecar.to_string(),

		method,

		params,

		timeout_ms,
	)
	.await
	|> Text)
}
