//! # Mountain::Command::TreeView::PersistTreeView
//!
//! ## What this is
//!
//! Tauri command `PersistTreeView`: stub for serialising tree-view state
//! (expansion, selection, scroll position) for cross-session restore;
//! intended to wire `PersistTreeViewState` into `TreeView::Provider::Trait`
//! so `RestoreTreeView` can reapply.
//!
//! ## What it refuses
//!
//! - Any persistence: logs a warning and returns
//!   `{ "success": false, "error": "PersistTreeViewState method not implemented" }`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Persists tree view.
pub async fn PersistTreeView(
	_ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	_ViewID:String,
) -> Result<Value, String> {
	dev_log!("commands", "warn: PersistTreeView not implemented");

	Ok(
		json!({ "success": false, "error": "PersistTreeViewState method not implemented" }),
	)
}
