//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::SendEnvironmentVariableCollections: seeds the extension host with the registered environment-variable collections (`$initEnvironmentVariableCollections`) when any exist

/// Seeds the extension host with the registered environment-variable
/// collections (`$initEnvironmentVariableCollections`) when any exist.
pub(crate) async fn Fn(Provider: &Arc<dyn IPC::Provider::IPCProviderTrait>) {
	let Collections = super::super::super::super::super::TerminalEnvironmentCollection::Apply::Serialize::Fn();

	let HasEntries =
		Collections.as_array().map(|Items| !Items.is_empty()).unwrap_or(false);

	if HasEntries {
		SendCocoonNotification(
			Provider,
			"$initEnvironmentVariableCollections",
			Collections,
		)
		.await;
	}
}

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

use super::super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Default::SendCocoonNotification::Fn as SendCocoonNotification,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
