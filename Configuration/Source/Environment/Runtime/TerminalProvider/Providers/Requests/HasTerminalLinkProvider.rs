//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::HasTerminalLinkProvider: returns whether any terminal-link provider is registered

/// Returns whether any terminal-link provider is registered.
pub(crate) fn Fn(Environment: &MountainEnvironment) -> bool {
	Environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.values()
		.any(|DTO| {
			matches!(
				DTO.ProviderType,
				ProviderType::DTOProviderType::TerminalLink
			)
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
