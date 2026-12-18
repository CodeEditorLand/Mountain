//! # Mountain::Command::TreeView::PersistTreeView
//!
//! ## What this is
//!
//! Tauri command `PersistTreeView`: serialises tree-view state (expansion,
//! selection, scroll position) for cross-session restore through
//! `TreeView::Provider::Trait::PersistTreeViewState` and answers
//! `{ "success": true, "state": <persisted state> }`.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to persist tree view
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
/// Persists tree view state.
pub async fn PersistTreeView(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,
) -> Result<Value, String> {
	dev_log!("commands", "persisting TreeView state for '{}'", ViewID);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

	match TreeProvider.PersistTreeViewState(ViewID.clone()).await {
		Ok(StateValue) => Ok(json!({ "success": true, "state": StateValue })),

		Err(Error) => {
			let ErrorMessage =
				format!("Failed to persist tree view '{}': {}", ViewID, Error);

			dev_log!("commands", "error: {}", ErrorMessage);

			Err(ErrorMessage)
		},
	}
}
