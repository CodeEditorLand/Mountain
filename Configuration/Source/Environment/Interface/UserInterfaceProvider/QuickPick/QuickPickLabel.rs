//! # LibraryMountain::Environment::Interface::UserInterfaceProvider::QuickPick::QuickPickLabel: leaf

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
use uuid::Uuid;
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;
/// Extracts the label from one selected quick-pick item.
///
/// Sky's native `QuickInput` path resolves selected items as objects
/// (`{ label, description, detail, picked, ... }`) while its fallback path
/// resolves plain label strings. Both shapes normalize to the label string
/// this provider's `ShowQuickPick` contract returns.
pub(in crate::Environment::Interface::UserInterfaceProvider) fn Fn(Item:&Value) -> Option<String> {
	match Item {
		Value::String(Label) => Some(Label.clone()),

		Value::Object(Object) => {
			Object.get("label").and_then(Value::as_str).map(str::to_string)
		},

		_ => None,
	}
}
