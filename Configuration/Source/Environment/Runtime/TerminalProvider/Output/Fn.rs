//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::Fn: default mode: returns all buffered terminal output for replay - each entry is a `(terminal_id, bytes)` pair, ordered by terminal id

/// Default mode: returns all buffered terminal output for replay - each entry
/// is a `(terminal_id, bytes)` pair, ordered by terminal id. Called on
/// `sky:replay-events` to recover output that arrived before SkyBridge's
/// listener was installed.
#[cfg(not(feature = "ReactorTerminal"))]
pub fn Fn() -> Vec<(u64, Vec<u8>)> {
	TerminalOutputBuffer().range_cloned::<u64, _>(..).collect()
}

/// `ReactorTerminal` mode: snapshots every replay shard and merges the entries
/// in terminal-id order, matching the default `BBTreeMap` replay order.
#[cfg(feature = "ReactorTerminal")]
pub async fn Fn() -> Vec<(u64, Vec<u8>)> {
	super::ReplayRouter::ReplayAll().await
}

/// Default mode: returns a snapshot of the buffered output for one terminal.
/// Used by `localPty:start` to replay output that arrived before the workbench
/// registered the PTY in `_ptys`.
#[cfg(not(feature = "ReactorTerminal"))]
pub fn ForTerminal(TerminalID: u64) -> Vec<u8> {
	TerminalOutputBuffer()
		.read(&TerminalID, |_, Entry| Entry.clone())
		.unwrap_or_default()
}

/// `ReactorTerminal` mode: asks the terminal's replay shard for its current
/// `ByteRing` contents (oldest-to-newest), or an empty vector when absent.
#[cfg(feature = "ReactorTerminal")]
pub async fn ForTerminal(TerminalID: u64) -> Vec<u8> {
	super::ReplayRouter::Snapshot(TerminalID).await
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

#[cfg(not(feature = "ReactorTerminal"))]
use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	TerminalOutputBuffer::Fn as TerminalOutputBuffer,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
