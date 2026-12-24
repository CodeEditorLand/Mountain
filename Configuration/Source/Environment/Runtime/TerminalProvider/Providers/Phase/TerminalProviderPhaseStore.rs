//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::TerminalProviderPhaseStore: leaf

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
/// Process-wide lifecycle phases for the terminal provider callback families.
///
/// The state machine is `ProviderRegistered -> Requested -> Reply ->
/// Activated`: registration is recorded by the `Terminal.Register*Provider` /
/// `Terminal.StartLinkProvider` Track arms, `Requested` when a `$provide*`
/// sender starts a Cocoon request, `Reply` when the ext host answers, and
/// `Activated` for the callbacks that have a follow-up activation step
/// (`$activateLink` and `$createContributedProfileTerminal`). Completion and
/// quick-fix callbacks have no activation callback, so they end at `Reply`.
pub(in crate::Environment::Runtime::TerminalProvider) static Const:OnceLock<BBTreeMap<String, String>> =
	OnceLock::new();
