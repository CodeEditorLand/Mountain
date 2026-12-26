//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::TerminalOutputBuffer: leaf

/// Default mode only: returns the initialised replay-buffer map. With
/// `ReactorTerminal` enabled this module is not compiled; replay buffers are
/// reached through `ReplayRouter`'s shard handles instead.
pub(crate) fn Fn() -> &'static BBTreeMap<u64, Vec<u8>> {

	OutputBuffer.get_or_init(BBTreeMap::new)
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

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	OutputBuffer::Const as OutputBuffer,
};

use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
