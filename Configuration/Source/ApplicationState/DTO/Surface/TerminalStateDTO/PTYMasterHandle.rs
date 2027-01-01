//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::PTYMasterHandle: PTYMasterHandle

/// Thread-safe handle around a portable-pty master PTY. We keep the handle
/// alive past CreateTerminal so Resize / drop-to-kill semantics work. Not
/// Clone / Serialize; the surrounding struct marks it `#[serde(skip)]`.
pub type TerminalStateDTOPTYMasterHandle = Arc<parking_lot::Mutex<Box<dyn MasterPty + Send>>>;

use std::{path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

