//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::RequireProviderHandle: refuses a zero provider handle for a terminal provider registration

/// Refuses a zero provider handle for a terminal provider registration.
pub(crate) fn Fn(ProviderHandle: u32) -> Result<(), Error_Common::ErrorCommon> {
	if ProviderHandle == 0 {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "ProviderHandle".into(),
			Reason:
				"A terminal provider registration requires a non-zero handle"
					.into(),
		});
	}

	Ok(())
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
