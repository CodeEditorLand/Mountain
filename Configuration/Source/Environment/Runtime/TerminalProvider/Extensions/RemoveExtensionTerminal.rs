//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::RemoveExtensionTerminal: removes an extension terminal from the registry; returns whether it existed

/// Removes an extension terminal from the registry; returns whether it existed.
pub(crate) fn Fn(TerminalID: u64) -> bool {
	match ExtensionTerminalMap().remove(&TerminalID) {
		Some(Entry) => {
			ForgetExtHostTerminal(Entry.ExtHostTerminalID.as_deref());

			true
		},

		None => false,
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
	ExtensionTerminalMap::Fn as ExtensionTerminalMap,
	ForgetExtHostTerminal::Fn as ForgetExtHostTerminal,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
