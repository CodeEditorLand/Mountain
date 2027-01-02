//! # LibraryMountain::Environment::Runtime::TerminalProvider::Extensions::ExtHostTerminalOwners: maps an ext host terminal id to the host terminal id that already owns it

/// Maps an ext host terminal id to the host terminal id that already owns it.
///
/// One generation-fenced session scope: `ClearExtHostTerminals` empties it and
/// advances its generation when an extension host exits, is killed or a fresh
/// one is launched, so a new session reusing an old ext-host terminal id can
/// never resolve to a dead host terminal id.
pub(crate) static Const: Hosted::SessionScope::SessionScope<String, u64> =
	Hosted::SessionScope::SessionScope::New();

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

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
