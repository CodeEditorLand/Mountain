//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::GetWorkingDirectory: GetWorkingDirectory

impl Struct {
	/// Returns the working directory as a string, or an empty string if unset.
	pub fn GetWorkingDirectory(&self) -> String {
		self.CurrentWorkingDirectory
			.as_ref()
			.and_then(|Path| Path.to_str())
			.unwrap_or("")
			.to_string()
	}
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
