//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::ClearTerminalProviderPhases: drops every terminal-provider phase row

/// Drops every terminal-provider phase row.
///
/// Called when a new Cocoon channel opens: the restarted extension host owns
/// no registrations yet, so any remaining row belongs to the dead host and
/// would otherwise survive until that provider re-registers or unregisters.
pub(crate) fn Fn() {
	let Keys: Vec<String> = TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, _)| Key)
		.collect();

	for Key in Keys {
		let _ = TerminalProviderPhaseMap().remove(&Key);
	}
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
