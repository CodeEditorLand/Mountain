//! # Mountain::Command::TreeView::OnTreeViewSelectionChanged
//!
//! ## What this is
//!
//! Tauri command `OnTreeViewSelectionChanged`: stub for notifying the provider
//! when tree-item selection changes (multi-select via `SelectedHandles`);
//! intended to wire `OnTreeSelectionChanged` into `TreeView::Provider::Trait`
//! so providers can drive context-specific actions or detail-view updates.
//!
//! ## What it refuses
//!
//! - Any provider notification: logs a warning and returns
//!   `{ "success": false, "error": "OnTreeSelectionChanged method not implemented" }`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Ons tree view selection changed.
pub async fn OnTreeViewSelectionChanged(
	_ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	_ViewID:String,

	_SelectedHandles:Vec<String>,
) -> Result<Value, String> {
	dev_log!("commands", "warn: OnTreeViewSelectionChanged not implemented");

	Ok(
		json!({ "success": false, "error": "OnTreeSelectionChanged method not implemented" }),
	)
}
