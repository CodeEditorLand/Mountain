//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO::PtyMasterHandle: PtyMasterHandle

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

/// Thread-safe handle around a portable-pty master PTY. We keep the handle
/// alive past CreateTerminal so Resize / drop-to-kill semantics work. Not
/// Clone / Serialize; the surrounding struct marks it `#[serde(skip)]`.
pub type Type = Arc<parking_lot::Mutex<Box<dyn MasterPty + Send>>>;
