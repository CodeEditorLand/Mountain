//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::SendTerminalProviderRequest: sends one terminal provider callback request to `cocoon-main` and awaits the ext host's reply

/// Sends one terminal provider callback request to `cocoon-main` and awaits
/// the ext host's reply.
///
/// `ReactorProviders` classification: the provider callbacks
/// (`$provideLinks`, `$provideTerminalCompletions`,
/// `$provideTerminalQuickFixes`, `$createContributedProfileTerminal`) are
/// manifest requests on `ExtHostTerminalService` sent as bare wires. Under
/// `ReactorProviders` the request is admitted by the shared protocol proactor
/// through `Protocols::Sidecar_Request`, which resolves the bare wire to the
/// derived `ExtHostTerminalService` method while forwarding the original wire
/// verbatim with the same `cocoon-main` sidecar, 30 s timeout and payload. A
/// transport failure keeps the direct `IPCError` text. With the feature off
/// the original `SendRequestToSideCar` call is unchanged.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Method: &str,

	Parameters: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	#[cfg(feature = "ReactorProviders")]
	{
		let _ = Environment;

		crate::Environment::Language::ReactorProviders::Protocols::Sidecar_Request(
			"cocoon-main",

			Method,

			Parameters,

			30_000,
		)
		.await
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		let Provider: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Provider
			.SendRequestToSideCar(
				"cocoon-main".to_string(),
				Method.to_string(),
				Parameters,
				30_000,
			)
			.await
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
