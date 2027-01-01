//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxArgumentLength: MaxArgumentLength

/// Maximum argument string length
pub(crate) const Const:usize = 4096;

use std::{path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

