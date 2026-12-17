//! # Mountain::Command::TreeView::RestoreTreeView
//!
//! ## What this is
//!
//! Tauri command `RestoreTreeView`: stub for deserialising and applying
//! tree-view state captured by `PersistTreeView` when a view is recreated or
//! the workspace reloads; intended to wire `RestoreTreeViewState` into
//! `TreeView::Provider::Trait`.
//!
//! ## What it refuses
//!
//! - Any restore: logs a warning and returns
//!   `{ "success": false, "error": "RestoreTreeViewState method not implemented" }`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Restores tree view.
pub async fn RestoreTreeView(
	_ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	_ViewID:String,

	_StateValue:Value,
) -> Result<Value, String> {
	dev_log!("commands", "warn: RestoreTreeView not implemented");

	Ok(
		json!({ "success": false, "error": "RestoreTreeViewState method not implemented" }),
	)
}
