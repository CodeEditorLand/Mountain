//! # LibraryMountain::Environment::Runtime::TerminalProvider::Providers::Requests::SendTerminalProviderRequest: leaf

/// Sends one terminal provider callback request to `cocoon-main` and awaits
/// the ext host's reply.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Method:&str,

	Parameters:Value,
) -> Result<Value, Error_Common::Enum> {

	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),

			Method.to_string(),

			Parameters,

			30_000,
		)
		.await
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

use super::super::super::super::super::super::{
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
