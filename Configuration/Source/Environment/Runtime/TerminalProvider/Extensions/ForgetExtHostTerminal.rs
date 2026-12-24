//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ForgetExtHostTerminal: leaf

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
use super::super::Owners::ExtHostTerminalOwnerMap::Fn as ExtHostTerminalOwnerMap;
/// Drops the ext-host-id ownership mapping for one terminal.
pub(in crate::Environment::Runtime::TerminalProvider) fn Fn(ExtHostTerminalId:Option<&str>) {
	if let Some(ExtHostTerminalId) = ExtHostTerminalId {
		if !ExtHostTerminalId.is_empty() {
			let _ = ExtHostTerminalOwnerMap()
				.remove(&ExtHostTerminalId.to_string());
		}
	}
}
