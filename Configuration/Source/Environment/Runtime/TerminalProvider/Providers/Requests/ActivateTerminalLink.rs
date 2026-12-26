//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ActivateTerminalLink: leaf

/// Forwards `$activateLink(terminalId, linkId)` to the extension host.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	TerminalID:u64,

	LinkID:u64,
) -> Result<(), Error_Common::Enum> {

	if !HasTerminalLinkProvider(Environment) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalLinkProvider".into(),
			Reason:"no terminal link provider is registered".into(),
		});
	}

	let Key = TerminalProviderPhaseKey("link", "");

	MarkTerminalProviderPhase(&Key, "Requested");

	{
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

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
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
