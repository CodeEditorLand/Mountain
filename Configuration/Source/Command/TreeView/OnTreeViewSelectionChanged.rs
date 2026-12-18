//! # Mountain::Command::TreeView::OnTreeViewSelectionChanged
//!
//! ## What this is
//!
//! Tauri command `OnTreeViewSelectionChanged`: notifies the provider when
//! tree-item selection changes (multi-select via `SelectedHandles`) through
//! `TreeView::Provider::Trait::OnTreeSelectionChanged` and answers
//! `{ "success": true }`.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to report tree view
//!   selection for '<id>': ..."`.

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
/// Reports tree view selection changes.
pub async fn OnTreeViewSelectionChanged(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	SelectedHandles:Vec<String>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"TreeView '{}' selection changed ({} handle(s))",
		ViewID,
		SelectedHandles.len()
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

	match TreeProvider
		.OnTreeSelectionChanged(ViewID.clone(), SelectedHandles)
		.await
	{
		Ok(()) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to report tree view selection for '{}': {}",
				ViewID, Error
			);

			dev_log!("commands", "error: {}", ErrorMessage);

			Err(ErrorMessage)
		},
	}
}
