//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::Request::Path_Of_Value: extracts a filesystem path from one dialog reply item (bare path string or `{ fsPath | path }` object)

// --- Internal Helper Functions ---

/// Extracts a filesystem path from one dialog reply item (bare path string or
/// `{ fsPath | path }` object).
pub(crate) fn Fn(Value: &Value) -> Option<PathBuf> {
	match Value {
		Value::String(Text) => {
			match Text.is_empty() {
				true => None,

				false => Some(PathBuf::from(Text)),
			}
		},

		Value::Object(Map) => {
			Map.get("fsPath")
				.or_else(|| Map.get("path"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(PathBuf::from)
		},

		_ => None,
	}
}

use std::path::PathBuf;

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	UserInterface::{
		DTO::{
			InputBox,
			OpenDialog,
			QuickPick,
			QuickPickItem,
			SaveDialog,
			Severity,
		},
		Provider,
	},
};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Emitter;
use tauri_plugin_dialog::{DialogExt, FilePath};
use tokio::time::{Duration, timeout};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
