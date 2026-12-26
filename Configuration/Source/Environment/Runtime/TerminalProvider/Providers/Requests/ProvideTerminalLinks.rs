//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ProvideTerminalLinks: leaf

/// Forwards `$provideLinks(terminalId, line)` to the extension host.
///
/// Returns `[]` when no terminal-link provider is registered (the workbench
/// sees the same empty answer it would get from an ext host with zero link
/// providers); a transport failure is returned as `IPCError`.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	TerminalID:u64,

	Line:String,
) -> Result<Value, Error_Common::Enum> {

	if !HasTerminalLinkProvider(Environment) {
		return Ok(json!([]));
	}

	let Key = TerminalProviderPhaseKey("link", "");

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,

		"$provideLinks",

		json!([TerminalID, Line]),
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
		HasTerminalLinkProvider::Fn as HasTerminalLinkProvider,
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
