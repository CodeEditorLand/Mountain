//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::HasInputChannel: HasInputChannel

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;
use portable_pty::MasterPty;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex as TokioMutex;
use tokio::sync::mpsc as TokioMPSC;
use tokio::task::JoinHandle;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct;

impl Struct {
	/// Checks if the terminal has an active PTY input channel.
	pub fn HasInputChannel(&self) -> bool { self.PTYInputTransmitter.is_some() }
}
