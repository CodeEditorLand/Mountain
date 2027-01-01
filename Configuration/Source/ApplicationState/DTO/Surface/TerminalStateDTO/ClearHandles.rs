//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::ClearHandles: ClearHandles

impl SurfaceTerminalStateDTO {

	/// Clears the runtime handles (useful when terminating terminal).
	pub fn ClearHandles(&mut self) {
		self.PTYInputTransmitter = None;

		self.ReaderTaskHandle = None;

		self.ProcessWaitHandle = None;

		self.PTYMaster = None;

		self.ProcessKiller = None;

		self.PTYStarted = false;

		self.PendingOutput.clear();
	}
}

use std::{path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO;

