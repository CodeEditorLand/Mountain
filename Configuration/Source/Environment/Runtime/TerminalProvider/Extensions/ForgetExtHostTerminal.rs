//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ForgetExtHostTerminal: drops the ext-host-id ownership mapping for one terminal

/// Drops the ext-host-id ownership mapping for one terminal.
pub(crate) fn Fn(ExtHostTerminalID: Option<&str>) {
	if let Some(ExtHostTerminalID) = ExtHostTerminalID {
		if !ExtHostTerminalID.is_empty() {
			let _ = ExtHostTerminalOwnerMap()
				.Remove(&ExtHostTerminalID.to_string());
		}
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

use super::super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Owners::ExtHostTerminalOwnerMap::Fn as ExtHostTerminalOwnerMap,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
