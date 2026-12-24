//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Contract::Pending: pending request table type
//!

use std::{collections::HashMap, sync::Mutex};

use serde_json::Value;
use tokio::sync::oneshot;

/// Request id -> the oneshot that receives the webview's marks array.
pub(in crate::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks) type Type = Mutex<HashMap<String, oneshot::Sender<Value>>>;
