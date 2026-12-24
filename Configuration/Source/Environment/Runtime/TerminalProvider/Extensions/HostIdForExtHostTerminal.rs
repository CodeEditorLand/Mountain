//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::HostIdForExtHostTerminal: leaf

/// Returns the host terminal id already owned by `ExtHostTerminalId`.
pub(crate) fn Fn(ExtHostTerminalId:&str) -> Option<u64> {
	if ExtHostTerminalId.is_empty() {
		return None;
	}

	ExtHostTerminalOwnerMap().read(&ExtHostTerminalId.to_string(), |_, ID| *ID)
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
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::ExtHostTerminalOwnerMap::Fn as ExtHostTerminalOwnerMap;
