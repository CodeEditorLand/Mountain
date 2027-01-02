//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ActivateTerminalLink: forwards `$activateLink(terminalId, linkId)` to the extension host

/// Forwards `$activateLink(terminalId, linkId)` to the extension host.
///
/// `ReactorProviders` classification: the transport manifest declares
/// `Reverse/$activateLink/Notification`, so this is a fire-and-forget
/// notification, not a request/reply invocation. It stays on the direct
/// `SendNotificationToSideCar` path because this trait method returns a
/// caller-visible `Result` and advances the provider phase only when Cocoon
/// accepted the notification; queuing it through `ReactorBestEffort` would
/// turn an immediate transport refusal into `Ok(())`. Under `ReactorBestEffort`
/// the IPC provider's direct notification path still submits the wire to the
/// bounded best-effort proactor and returns a non-accepted outcome as the
/// `IPCError` propagated by `?` below.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	TerminalID: u64,

	LinkID: u64,
) -> Result<(), Error_Common::ErrorCommon> {
	if !HasTerminalLinkProvider(Environment) {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "TerminalLinkProvider".into(),
			Reason: "no terminal link provider is registered".into(),
		});
	}

	let Key = TerminalProviderPhaseKey("link", "");

	MarkTerminalProviderPhase(&Key, "Requested");

	{
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$activateLink".to_string(),
		json!([TerminalID, LinkID]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	MarkTerminalProviderPhase(&Key, "Activated");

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

use super::super::{
	super::{
		super::super::super::{
			MountainEnvironment::MountainEnvironment,
			Utility,
		},
		Phase::{
			MarkTerminalProviderPhase::Fn as MarkTerminalProviderPhase,
			TerminalProviderPhaseKey::Fn as TerminalProviderPhaseKey,
		},
	},
	Providers::HasTerminalLinkProvider::Fn as HasTerminalLinkProvider,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
