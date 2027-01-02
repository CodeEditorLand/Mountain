//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ProvideTerminalQuickFixes: forwards `$provideTerminalQuickFixes(providerId, matchResult)` to the extension host

/// Forwards `$provideTerminalQuickFixes(providerId, matchResult)` to the
/// extension host.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ProviderID: String,

	MatchResult: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	if !HasTerminalQuickFixProvider(Environment, &ProviderID) {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "TerminalQuickFixProvider".into(),
			Reason: format!(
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
	Providers::{
		HasTerminalQuickFixProvider::Fn as HasTerminalQuickFixProvider,
		SendTerminalProviderRequest::Fn as SendTerminalProviderRequest,
	},
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
