//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::Support::MaxShellArguments: MaxShellArguments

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

/// Maximum number of shell arguments
pub(in super::super) const Const:usize = 100;
