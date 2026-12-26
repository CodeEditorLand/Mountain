//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ProvideTerminalQuickFixes: leaf

/// Forwards `$provideTerminalQuickFixes(providerId, matchResult)` to the
/// extension host.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderID:String,

	MatchResult:Value,
) -> Result<Value, Error_Common::Enum> {

	if !HasTerminalQuickFixProvider(Environment, &ProviderID) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalQuickFixProvider".into(),
			Reason:format!(
				"no terminal quick-fix provider is registered for id '{}'",

				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("quickFix", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,

		"$provideTerminalQuickFixes",

		json!([ProviderID, MatchResult]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	Ok(Reply)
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
	Providers::{
		HasTerminalQuickFixProvider::Fn as HasTerminalQuickFixProvider,
		SendTerminalProviderRequest::Fn as SendTerminalProviderRequest,
	},
};

use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
