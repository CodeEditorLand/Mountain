//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::CreateContributedProfileTerminal: leaf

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
use super::super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::super::super::Output::Fn::Fn as Fn;
use super::super::super::Phase::TerminalProviderPhaseKey::Fn as TerminalProviderPhaseKey;
use super::super::super::Phase::MarkTerminalProviderPhase::Fn as MarkTerminalProviderPhase;
use super::super::Providers::HasTerminalProfileProvider::Fn as HasTerminalProfileProvider;
use super::super::Providers::SendTerminalProviderRequest::Fn as SendTerminalProviderRequest;
/// Forwards `$createContributedProfileTerminal(providerId, options)` to the
/// extension host and marks the profile provider `Activated` once the ext
/// host accepted the request.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderID:String,

	Options:Value,
) -> Result<Value, Error_Common::Enum> {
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
		let ExtHostTerminalId =
			format!("land.default.{}", uuid::Uuid::new_v4());

		let Reply = Environment
			.CreateTerminal(json!({
				"extHostTerminalId": ExtHostTerminalId,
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
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalProfileProvider".into(),
			Reason:format!(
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
