//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxEnvironmentVariables: MaxEnvironmentVariables

/// Maximum number of environment variables
pub(crate) const Const:usize = 1000;

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};
