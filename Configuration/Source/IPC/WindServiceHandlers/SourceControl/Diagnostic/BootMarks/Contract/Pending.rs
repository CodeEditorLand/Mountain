//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Contract::Pending: pending request table type

/// Request id -> the oneshot that receives the webview's marks array.
pub(in crate::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks) type ContractPendingType =
	Mutex<BBTreeMap<String, oneshot::Sender<Value>>>;

use std::sync::Mutex;

use serde_json::Value;

use tokio::sync::oneshot;

use bbtree::unsync::BBTreeMap;
