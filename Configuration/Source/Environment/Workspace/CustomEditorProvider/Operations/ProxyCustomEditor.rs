//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Operations::ProxyCustomEditor: sends one `ExtHostCustomEditors$<method_suffix>` request to `Sidecar` and returns the reply, mirroring `ProxyCocoon`'s method/error handling

/// Sends one `ExtHostCustomEditors$<method_suffix>` request to `Sidecar` and
/// returns the reply, mirroring `ProxyCocoon`'s method/error handling.
pub(crate) async fn Fn(
	run_time: &Arc<ApplicationRunTime>,

	Sidecar: &str,

	method_suffix: &str,

	params: Value,

	timeout_ms: u64,
) -> Result<Value, String> {
	let ipc: Arc<dyn IPC::Provider::IPCProviderTrait> =
		run_time.Environment.Require();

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
