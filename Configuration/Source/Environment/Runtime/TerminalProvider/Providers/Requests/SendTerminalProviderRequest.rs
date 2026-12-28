//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::SendTerminalProviderRequest: leaf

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
	Environment:&MountainEnvironment,

	Method:&str,

	Parameters:Value,
) -> Result<Value, Error_Common::Enum> {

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
		let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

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

use super::super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
