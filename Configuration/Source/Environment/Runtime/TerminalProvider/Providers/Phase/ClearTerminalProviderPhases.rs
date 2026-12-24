//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Phase::ClearTerminalProviderPhases: leaf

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
use super::TerminalProviderPhaseMap::Fn as TerminalProviderPhaseMap;
/// Drops every terminal-provider phase row.
///
/// Called when a new Cocoon channel opens: the restarted extension host owns
/// no registrations yet, so any remaining row belongs to the dead host and
/// would otherwise survive until that provider re-registers or unregisters.
pub(crate) fn Fn() {
	let Keys:Vec<String> = TerminalProviderPhaseMap()
		.range_cloned::<String, _>(..)
		.map(|(Key, _)| Key)
		.collect();

	for Key in Keys {
		let _ = TerminalProviderPhaseMap().remove(&Key);
	}
}
