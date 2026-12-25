//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::Fn: leaf

/// Returns all buffered terminal output for replay - each entry is a
/// `(terminal_id, bytes)` pair. Called on `sky:replay-events` to
/// recover output that arrived before SkyBridge's listener was installed.
pub fn Fn() -> Vec<(u64, Vec<u8>)> {
	TerminalOutputBuffer().range_cloned::<u64, _>(..).collect()
}

/// Returns a snapshot of the buffered output for one terminal. Used by
/// `localPty:start` to replay output that arrived before the workbench
/// registered the PTY in `_ptys`.
pub fn ForTerminal(TerminalID:u64) -> Vec<u8> {
	TerminalOutputBuffer()
		.read(&TerminalID, |_, Entry| Entry.clone())
		.unwrap_or_default()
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
	TerminalOutputBuffer::Fn as TerminalOutputBuffer,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
