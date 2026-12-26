//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxTerminalNameLength: MaxTerminalNameLength

/// Maximum terminal name length
pub(crate) const Const:usize = 128;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};
