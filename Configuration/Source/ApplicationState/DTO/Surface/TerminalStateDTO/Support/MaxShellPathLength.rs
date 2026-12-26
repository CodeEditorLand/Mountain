//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxShellPathLength: MaxShellPathLength

/// Maximum shell path length
pub(crate) const Const:usize = 1024;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};
