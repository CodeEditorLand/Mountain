//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::StartExtensionTerminal: sends `$startExtensionTerminal` and awaits the ext host's acknowledgement

/// Sends `$startExtensionTerminal` and awaits the ext host's acknowledgement.
///
/// Under the native extension-host RPC relay the stock renderer's
/// `MainThreadTerminalService` requests the extension terminal start itself,
/// so this leaf returns without sending; the non-native fallback keeps the
/// request so Cocoon opens the extension pseudoterminal.
///
/// `ReactorProviders` classification: the transport manifest declares the bare
/// wire `Reverse/$startExtensionTerminal/Request` on `ExtHostTerminalService`,
/// so under `ReactorProviders` the request is admitted by the shared protocol
/// proactor through `Protocols::Sidecar_Request` with the existing direct
/// `SendRequest` as the invoker, the same `cocoon-main` sidecar, the same 5 s
/// timeout and the same `[TerminalID]` payload. A transport failure keeps the
/// direct `IPCError` text and is logged below. With the feature off the
/// original `SendRequestToSideCar` call is unchanged.
pub(crate) async fn Fn(
	Provider: &Arc<dyn IPC::Provider::IPCProviderTrait>,

	TerminalID: u64,
) {
	if crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive() {
		return;
	}

	if let Err(Error) = {
		#[cfg(feature = "ReactorProviders")]
		{
			let _ = Provider;

			crate::Environment::Language::ReactorProviders::Protocols::Sidecar_Request(
				"cocoon-main",

				"$startExtensionTerminal",

				json!([TerminalID]),

				5000,
			)
			.await
		}

		#[cfg(not(feature = "ReactorProviders"))]
		{
			Provider
				.SendRequestToSideCar(
					"cocoon-main".to_string(),
					"$startExtensionTerminal".to_string(),
					json!([TerminalID]),
					5000,
				)
				.await
		}
	} {
		dev_log!(
			"terminal",
			"warn: [TerminalProvider] $startExtensionTerminal failed ID={}: {}",
			TerminalID,
			Error
		);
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
