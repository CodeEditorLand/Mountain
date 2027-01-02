//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::CreateContributedProfileTerminal: forwards `$createContributedProfileTerminal(providerId, options)` to the extension host and marks the provider `Activated` once accepted

/// Forwards `$createContributedProfileTerminal(providerId, options)` to the
/// extension host and marks the profile provider `Activated` once the ext
/// host accepted the request.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ProviderID: String,

	Options: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	// Built-in default profile: the workbench registers `land.default` as its
	// internal default profile provider, so resolve the shell here instead of
	// forwarding to the extension host (which has no such provider).
	if ProviderID == "land.default" {
		let Key = TerminalProviderPhaseKey("profile", &ProviderID);

		MarkTerminalProviderPhase(&Key, "ProviderRegistered");

		MarkTerminalProviderPhase(&Key, "Requested");

		let (DefaultProfile, _) =
			super::super::super::super::super::super::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
				Environment,
			)
			.await;

		// A generated ext-host terminal id lets the Sky bridge create the
		// workbench instance for the native terminal (the same path a native
		// extension terminal takes); the later `localPty:createProcess` for
		// that id reuses this host terminal instead of spawning a second PTY.
		let ExtHostTerminalID =
			format!("land.default.{}", Hosted::Identity::UUID::Mint());

		let Reply = Environment
			.CreateTerminal(json!({
				"extHostTerminalId": ExtHostTerminalID,
				"name": DefaultProfile.Name,
				"shellArgs": DefaultProfile.Args,
				"shellPath": DefaultProfile.Path,
			}))
			.await?;

		MarkTerminalProviderPhase(&Key, "Reply");

		MarkTerminalProviderPhase(&Key, "Activated");

		return Ok(Reply);
	}

	if !HasTerminalProfileProvider(Environment, &ProviderID) {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "TerminalProfileProvider".into(),
			Reason: format!(
				"no terminal profile provider is registered for id '{}'",
				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("profile", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$createContributedProfileTerminal",
		json!([ProviderID, Options]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	MarkTerminalProviderPhase(&Key, "Activated");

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
		HasTerminalProfileProvider::Fn as HasTerminalProfileProvider,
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
