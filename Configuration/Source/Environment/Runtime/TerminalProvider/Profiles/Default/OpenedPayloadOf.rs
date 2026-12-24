//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Default::OpenedPayloadOf: leaf

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};
use bbtree::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Terminal,
	Terminal::Provider::Trait as _,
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
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::super::Output::Fn::Fn as Fn;
/// Builds the `$acceptTerminalOpened` payload from creation options.
pub(in crate::Environment::Runtime::TerminalProvider) fn Fn(
	TerminalID:u64,

	Name:&str,

	Pid:Option<i64>,

	ExtHostTerminalId:Option<&str>,

	OptionsValue:&Value,
) -> Value {
	let mut Payload:serde_json::Map<String, Value> = serde_json::Map::new();

	Payload.insert("id".to_string(), json!(TerminalID));

	Payload.insert("name".to_string(), json!(Name));

	if let Some(Pid) = Pid {
		if Pid != 0 {
			Payload.insert("pid".to_string(), json!(Pid));
		}
	}

	if let Some(ExtHostTerminalId) = ExtHostTerminalId {
		if !ExtHostTerminalId.is_empty() {
			Payload.insert(
				"extHostTerminalId".to_string(),
				json!(ExtHostTerminalId),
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
