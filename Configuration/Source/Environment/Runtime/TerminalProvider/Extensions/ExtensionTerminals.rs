//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ExtensionTerminals: extension-owned pseudoterminals keyed by the host terminal id

/// Extension-owned pseudoterminals keyed by the host terminal id.
pub(crate) static Const: OnceLock<BBTreeMap<u64, ExtensionTerminal>> =
	OnceLock::new();

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};

use bbtree::BBTreeMap;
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
	ExtensionTerminal::ExtensionsExtensionTerminal as ExtensionTerminal,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
