//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::TerminalOutputBuffer: default mode only: returns the initialised replay-buffer map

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

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	OutputBuffer::Const as OutputBuffer,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
