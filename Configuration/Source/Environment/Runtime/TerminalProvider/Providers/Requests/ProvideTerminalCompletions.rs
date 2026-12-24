//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::ProvideTerminalCompletions: leaf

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
use super::super::Providers::HasTerminalCompletionProvider::Fn as HasTerminalCompletionProvider;
use super::super::Providers::SendTerminalProviderRequest::Fn as SendTerminalProviderRequest;
/// Forwards `$provideTerminalCompletions(providerId, options)` to the
/// extension host.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderID:String,

	Options:Value,
) -> Result<Value, Error_Common::Enum> {
	if !HasTerminalCompletionProvider(Environment, &ProviderID) {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"TerminalCompletionProvider".into(),
			Reason:format!(
				"no terminal completion provider is registered for id '{}'",
				ProviderID
			),
		});
	}

	let Key = TerminalProviderPhaseKey("completion", &ProviderID);

	MarkTerminalProviderPhase(&Key, "Requested");

	let Reply = SendTerminalProviderRequest(
		Environment,
		"$provideTerminalCompletions",
		json!([ProviderID, Options]),
	)
	.await?;

	MarkTerminalProviderPhase(&Key, "Reply");

	Ok(Reply)
}
