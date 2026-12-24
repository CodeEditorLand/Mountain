//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::RemoveExtensionTerminal: leaf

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
use super::ExtensionTerminalMap::Fn as ExtensionTerminalMap;
use super::ForgetExtHostTerminal::Fn as ForgetExtHostTerminal;
/// Removes an extension terminal from the registry; returns whether it existed.
pub(crate) fn Fn(TerminalID:u64) -> bool {
	match ExtensionTerminalMap().remove(&TerminalID) {
		Some(Entry) => {
			ForgetExtHostTerminal(Entry.ExtHostTerminalId.as_deref());

			true
		},

		None => false,
	}
}
