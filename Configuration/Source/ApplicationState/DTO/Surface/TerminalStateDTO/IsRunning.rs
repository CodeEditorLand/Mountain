//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::IsRunning: IsRunning

impl Struct {
	/// Checks if the terminal process is currently running.
	pub fn IsRunning(&self) -> bool { self.OSProcessIdentifier.is_some() }
}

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
