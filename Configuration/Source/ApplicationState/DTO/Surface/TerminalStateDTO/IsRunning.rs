//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::IsRunning: IsRunning

impl SurfaceTerminalStateDTO {

	/// Checks if the terminal process is currently running.
	pub fn IsRunning(&self) -> bool { self.OSProcessIdentifier.is_some() }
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

