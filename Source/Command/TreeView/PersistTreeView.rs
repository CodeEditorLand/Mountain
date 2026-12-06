//! Tauri command - serialise tree-view state (expansion, selection,
//! scroll position) for cross-session restore.
//!
//! ## Stub
//!
//! Wire `PersistTreeViewState` into the `TreeView::Provider::Trait`
//! trait; persist to workspace storage or `ApplicationState` so
//! `RestoreTreeView` (sibling) can reapply.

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
