//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::TerminalProviderPhasesSnapshot: leaf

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
use super::TerminalProviderPhaseMap::Fn as TerminalProviderPhaseMap;
/// Returns every tracked provider phase as `[{ key, phase }]` in key order.
pub(crate) fn Fn() -> Vec<Value> {
	TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, Phase)| json!({ "key": Key, "phase": Phase }))
		.collect()
}
