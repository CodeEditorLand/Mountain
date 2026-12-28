//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ForgetExtHostTerminal: leaf

/// Drops the ext-host-id ownership mapping for one terminal.
pub(crate) fn Fn(ExtHostTerminalID:Option<&str>) {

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

use super::super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Owners::ExtHostTerminalOwnerMap::Fn as ExtHostTerminalOwnerMap,
};

use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
