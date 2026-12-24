//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::AppendTerminalOutput: leaf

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
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::MaxBufferedBytes::Const as MaxBufferedBytes;
use super::TerminalOutputBuffer::Fn as TerminalOutputBuffer;
use super::Fn::Fn as Fn;
/// Appends `Bytes` to the terminal's replay buffer, dropping the oldest bytes
/// when the buffer exceeds `MaxBufferedBytes`.
pub(crate) fn Fn(TerminalID:u64, Bytes:&[u8]) {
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
