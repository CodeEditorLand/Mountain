//! # LibraryMountain::Environment::Runtime::TerminalProvider::Output::RemoveTerminalOutputBuffer: leaf

/// Default mode: drops the replay buffer for `TerminalID`.
#[cfg(not(feature = "ReactorTerminal"))]
pub(crate) fn Fn(TerminalID:u64) { TerminalOutputBuffer().remove(&TerminalID); }

/// `ReactorTerminal` mode: clears `TerminalID`'s ring on its replay shard while
/// preserving the terminal's started flag. Default `clearBuffer` only drops
/// replay bytes; the terminal state's `PTYStarted` stays true, so later output
/// must still emit live. FIFO mailbox order keeps a subsequent snapshot from
/// seeing the cleared bytes.
#[cfg(feature = "ReactorTerminal")]
pub(crate) async fn Fn(TerminalID:u64) {

	super::ReplayRouter::Clear(TerminalID).await;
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

#[cfg(not(feature = "ReactorTerminal"))]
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
