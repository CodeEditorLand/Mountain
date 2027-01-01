//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::HasInputChannel: HasInputChannel

impl SurfaceTerminalStateDTO {

	/// Checks if the terminal has an active PTY input channel.
	pub fn HasInputChannel(&self) -> bool { self.PTYInputTransmitter.is_some() }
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

