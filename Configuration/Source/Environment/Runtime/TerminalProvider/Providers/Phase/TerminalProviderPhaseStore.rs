//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::TerminalProviderPhaseStore: process-wide lifecycle phases for the terminal provider callback families

/// Process-wide lifecycle phases for the terminal provider callback families.
///
/// The state machine is `ProviderRegistered -> Requested -> Reply ->
/// Activated`: registration is recorded by the `Terminal.Register*Provider` /
/// `Terminal.StartLinkProvider` Track arms, `Requested` when a `$provide*`
/// sender starts a Cocoon request, `Reply` when the ext host answers, and
/// `Activated` for the callbacks that have a follow-up activation step
/// (`$activateLink` and `$createContributedProfileTerminal`). Completion and
/// quick-fix callbacks have no activation callback, so they end at `Reply`.
pub(crate) static Const: OnceLock<BBTreeMap<String, String>> = OnceLock::new();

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
