//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::HasTerminalProfileProvider: leaf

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
use super::super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::super::super::Output::Fn::Fn as Fn;
/// Returns whether a terminal-profile provider is registered for `ProviderID`.
pub(in crate::Environment::Runtime::TerminalProvider) fn Fn(
	Environment:&MountainEnvironment,

	ProviderID:&str,
) -> bool {
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.values()
		.any(|Dto| {
			matches!(Dto.ProviderType, ProviderType::Enum::TerminalProfile)
				&& Dto
					.Options
					.as_ref()
					.and_then(|Options| Options.get("providerId"))
					.and_then(Value::as_str)
					== Some(ProviderID)
		})
}
