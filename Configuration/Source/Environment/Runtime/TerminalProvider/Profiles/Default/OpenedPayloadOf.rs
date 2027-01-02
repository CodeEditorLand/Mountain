//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Default::OpenedPayloadOf: builds the `$acceptTerminalOpened` payload from creation options

/// Builds the `$acceptTerminalOpened` payload from creation options.
pub(crate) fn Fn(
	TerminalID: u64,

	Name: &str,

	PID: Option<i64>,

	ExtHostTerminalID: Option<&str>,

	OptionsValue: &Value,
) -> Value {
	let mut Payload: serde_json::Map<String, Value> = serde_json::Map::new();

	Payload.insert("id".to_string(), json!(TerminalID));

	Payload.insert("name".to_string(), json!(Name));

	if let Some(PID) = PID {
		if PID != 0 {
			Payload.insert("pid".to_string(), json!(PID));
		}
	}

	if let Some(ExtHostTerminalID) = ExtHostTerminalID {
		if !ExtHostTerminalID.is_empty() {
			Payload.insert(
				"extHostTerminalId".to_string(),
				json!(ExtHostTerminalID),
			);
		}
	}

	if let Some(Value) =
		OptionsValue.get("shellPath").or_else(|| OptionsValue.get("executable"))
	{
		Payload.insert("executable".to_string(), Value.clone());
	}

	if let Some(Value) =
		OptionsValue.get("shellArgs").or_else(|| OptionsValue.get("args"))
	{
		Payload.insert("args".to_string(), Value.clone());
	}

	for (Target, Source) in [
		("cwd", "cwd"),
		("env", "env"),
		("hideFromUser", "hideFromUser"),
		("titleTemplate", "titleTemplate"),
	] {
		if let Some(Value) = OptionsValue.get(Source) {
			Payload.insert(Target.to_string(), Value.clone());
		}
	}

	Value::Object(Payload)
}

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};
use async_trait::async_trait;
use parking_lot::Mutex;
use portable_pty::{
	CommandBuilder,
	MasterPty,
	NativePtySystem,
	PtySize,
	PtySystem,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::sync::mpsc as TokioMPSC;

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
