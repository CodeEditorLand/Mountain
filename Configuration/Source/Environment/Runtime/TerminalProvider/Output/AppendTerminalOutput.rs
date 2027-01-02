//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::AppendTerminalOutput: default mode: appends `Bytes` to the terminal's replay buffer, dropping the oldest bytes when the buffer exceeds `MaxBufferedBytes`

/// Default mode: appends `Bytes` to the terminal's replay buffer, dropping the
/// oldest bytes when the buffer exceeds `MaxBufferedBytes`.
#[cfg(not(feature = "ReactorTerminal"))]
pub(crate) fn Fn(TerminalID: u64, Bytes: &[u8]) {
	let Map = TerminalOutputBuffer();

	let _ = Map.update_or_insert(TerminalID, Vec::new(), |_, Entry, _| {
		Entry.extend_from_slice(Bytes);

		// Drop oldest if over cap. Keep the trailing MaxBufferedBytes so
		// the prompt + most-recent context survive.
		if Entry.len() > MaxBufferedBytes {
			let DropCount = Entry.len() - MaxBufferedBytes;

			Entry.drain(..DropCount);
		}
	});
}

/// `ReactorTerminal` mode: enqueues `Bytes` on the typed replay shard that owns
/// `TerminalID` and returns the shard's started bit: `true` means the terminal
/// was already handed over by `Start`, so the caller should emit the chunk
/// live; `false` means the bytes were buffered for `Start` to replay. The
/// append and started check are one shard command, so the handoff is atomic.
/// The shard's `ByteRing` keeps the newest `MaxBufferedBytes`.
#[cfg(feature = "ReactorTerminal")]
pub(crate) async fn Fn(TerminalID: u64, Bytes: &[u8]) -> bool {
	super::ReplayRouter::Append(TerminalID, Bytes).await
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
	MaxBufferedBytes::Const as MaxBufferedBytes,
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
