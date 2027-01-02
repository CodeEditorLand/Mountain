//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::TerminalProviderPhasesSnapshot: returns every tracked provider phase as `[{ key, phase }]` in key order

/// Returns every tracked provider phase as `[{ key, phase }]` in key order.
pub(crate) fn Fn() -> Vec<Value> {
	TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, Phase)| json!({ "key": Key, "phase": Phase }))
		.collect()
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

use super::{
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	TerminalProviderPhaseMap::Fn as TerminalProviderPhaseMap,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
