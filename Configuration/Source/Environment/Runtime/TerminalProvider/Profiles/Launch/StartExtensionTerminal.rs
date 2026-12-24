//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::StartExtensionTerminal: leaf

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
/// Sends `$startExtensionTerminal` and awaits the ext host's acknowledgement.
pub(in crate::Environment::Runtime::TerminalProvider) async fn Fn(
	Provider:&Arc<dyn IPC::Provider::Trait>,

	TerminalID:u64,
) {
	if let Err(Error) = Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),
			"$startExtensionTerminal".to_string(),
			json!([TerminalID]),
			5000,
		)
		.await
	{
		dev_log!(
			"terminal",
			"warn: [TerminalProvider] $startExtensionTerminal failed ID={}: {}",
			TerminalID,
			Error
		);
	}
}
