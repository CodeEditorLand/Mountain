//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxShellArguments: MaxShellArguments

/// Maximum number of shell arguments
pub(crate) const Const:usize = 100;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};
