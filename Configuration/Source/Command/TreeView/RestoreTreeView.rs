//! # Mountain::Command::TreeView::RestoreTreeView
//!
//! ## What this is
//!
//! Tauri command `RestoreTreeView`: applies tree-view state captured by
//! `PersistTreeView` when a view is recreated or the workspace reloads, through
//! `TreeView::Provider::Trait::RestoreTreeViewState`, and answers
//! `{ "success": true }`.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to restore tree view
//!   '<id>': ..."`.

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	TreeView,
	TreeView::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

#[command]
/// Restores tree view state.
pub async fn RestoreTreeView(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	StateValue:Value,
) -> Result<Value, String> {
	dev_log!("commands", "restoring TreeView state for '{}'", ViewID);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

	match TreeProvider.RestoreTreeViewState(ViewID.clone(), StateValue).await {
		Ok(()) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage =
				format!("Failed to restore tree view '{}': {}", ViewID, Error);

			dev_log!("commands", "error: {}", ErrorMessage);

			Err(ErrorMessage)
		},
	}
}
