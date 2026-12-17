//! # Mountain::Command::TreeView::OnTreeViewExpansionChanged
//!
//! ## What this is
//!
//! Tauri command `OnTreeViewExpansionChanged`: stub for notifying the provider
//! when a tree node is expanded or collapsed; intended to wire
//! `OnTreeNodeExpanded` into `TreeView::Provider::Trait` so providers can
//! lazily load children or persist expansion state.
//!
//! ## What it refuses
//!
//! - Any provider notification: logs a warning and returns `{ "success": false,
//!   "error": "OnTreeNodeExpanded method not implemented" }`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{AppHandle, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

#[command]
/// Ons tree view expansion changed.
pub async fn OnTreeViewExpansionChanged(
	_ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	_ViewID:String,

	_ElementHandle:String,

	_IsExpanded:bool,
) -> Result<Value, String> {
	dev_log!("commands", "warn: OnTreeViewExpansionChanged not implemented");

	Ok(
		json!({ "success": false, "error": "OnTreeNodeExpanded method not implemented" }),
	)
}
