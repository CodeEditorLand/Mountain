//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::StartExtensionTerminal: leaf

/// Sends `$startExtensionTerminal` and awaits the ext host's acknowledgement.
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
	Provider:&Arc<dyn IPC::Provider::Trait>,

	TerminalID:u64,
) {
	let Result_ = {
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
	};

	if let Err(Error) = Result_ {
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

use super::super::super::super::super::{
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
