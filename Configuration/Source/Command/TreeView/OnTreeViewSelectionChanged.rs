//! # LibraryMountain::Command::TreeView::OnTreeViewSelectionChanged: reports a tree selection change
//!
//! ## Contract
//!
//! - `OnTreeViewSelectionChanged(ApplicationHandle, _State, ViewID,
//!   SelectedHandles) -> Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::OnTreeSelectionChanged(ViewID,
//!   SelectedHandles)` and answers `{ "success": true }` on `Ok(())`.
//! - `MUST` forward every handle in `SelectedHandles`, which may hold more than
//!   one entry for a multi-select.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to report tree view selection for
//!   '<ViewID>': <Error>"`, logged and returned (mechanism: `match` on the
//!   provider `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - An empty `SelectedHandles` is forwarded as an empty selection; it is not
//!   rejected here.
//! - Whether an unknown `ViewID` is tolerated is the provider's decision.

#[command]
/// Reports a tree selection change, including a multi-select, to the
/// tree-view provider.
///
/// # Errors
///
/// Returns `"Failed to report tree view selection for '<ViewID>': <Error>"`
/// when the tree-view provider refuses the call.
pub async fn OnTreeViewSelectionChanged(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	SelectedHandles: Vec<String>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"TreeView '{}' selection changed ({} handle(s))",
		ViewID,
		SelectedHandles.len()
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	TreeView,
	TreeView::Provider::TreeViewProviderTrait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
