//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::ClearHandles: ClearHandles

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
	/// Clears the runtime handles (useful when terminating terminal).
	pub fn ClearHandles(&mut self) {
		self.PTYInputTransmitter = None;

		self.ReaderTaskHandle = None;

		self.ProcessWaitHandle = None;

		self.PTYMaster = None;
	}
}
