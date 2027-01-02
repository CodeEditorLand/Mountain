//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::HasTerminalProfileProvider: returns whether a terminal-profile provider is registered for `ProviderID`

/// Returns whether a terminal-profile provider is registered for `ProviderID`.
pub(crate) fn Fn(Environment: &MountainEnvironment, ProviderID: &str) -> bool {
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.values()
		.any(|DTO| {
			matches!(
				DTO.ProviderType,
				ProviderType::DTOProviderType::TerminalProfile
			) && DTO
				.Options
				.as_ref()
				.and_then(|Options| Options.get("providerId"))
				.and_then(Value::as_str)
				== Some(ProviderID)
		})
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

use super::super::super::super::super::super::{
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
