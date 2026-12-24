//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::RequireProviderHandle: leaf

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
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::super::Output::Fn::Fn as Fn;
/// Refuses a zero provider handle for a terminal provider registration.
pub(in crate::Environment::Runtime::TerminalProvider) fn Fn(ProviderHandle:u32) -> Result<(), Error_Common::Enum> {
	if ProviderHandle == 0 {
		return Err(Error_Common::Enum::InvalidArgument {
			ArgumentName:"ProviderHandle".into(),
			Reason:
				"A terminal provider registration requires a non-zero handle"
					.into(),
		});
	}

	Ok(())
}
