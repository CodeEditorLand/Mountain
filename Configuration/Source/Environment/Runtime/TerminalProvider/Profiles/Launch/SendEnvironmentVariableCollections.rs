//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::SendEnvironmentVariableCollections: leaf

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
use super::super::Default::SendCocoonNotification::Fn as SendCocoonNotification;
/// Seeds the extension host with the registered environment-variable
/// collections (`$initEnvironmentVariableCollections`) when any exist.
pub(in crate::Environment::Runtime::TerminalProvider) async fn Fn(
	Provider:&Arc<dyn IPC::Provider::Trait>,
) {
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
