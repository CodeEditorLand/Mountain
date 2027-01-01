//! # LibraryMountain::Command::TreeView::GetTreeViewItem: fetches one tree item's metadata
//!
//! ## Contract
//!
//! - `GetTreeViewItem(ApplicationHandle, _State, ViewID, ElementHandle) ->
//!   Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::GetTreeItem(ViewID, ElementHandle)` and
//!   returns the item as JSON.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to get tree item for view
//!   '<ViewID>': <Error>"`, logged and returned (mechanism: `match` on the
//!   provider `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - The item's field set is the provider's serialisation, not fixed here.
//! - An unknown `ViewID` or `ElementHandle` is not rejected here; the provider
//!   decides.

#[command]
/// Fetches the metadata of one tree item as JSON.
///
/// # Errors
///
/// Returns `"Failed to get tree item for view '<ViewID>': <Error>"` when the
/// tree-view provider refuses the request.
pub async fn GetTreeViewItem(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	ElementHandle: String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting TreeView item for '{}', element: {}",
		ViewID,
		ElementHandle
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

	match TreeProvider.GetTreeItem(ViewID.clone(), ElementHandle).await {
		Ok(Item) => Ok(json!(Item)),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to get tree item for view '{}': {}",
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
