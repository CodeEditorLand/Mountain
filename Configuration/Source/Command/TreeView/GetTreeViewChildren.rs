//! # LibraryMountain::Command::TreeView::GetTreeViewChildren: fetches a tree node's children
//!
//! ## Contract
//!
//! - `GetTreeViewChildren(ApplicationHandle, _State, ViewID, ElementHandle) ->
//!   Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::GetChildren(ViewID, ElementHandle)` and
//!   returns the result as JSON; `ElementHandle = None` asks for the root
//!   level.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to get children for tree view
//!   '<ViewID>': <Error>"`, logged and returned (mechanism: `match` on the
//!   provider `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - The JSON shape is whatever the provider serialises; this command does not
//!   reshape or validate it.
//! - An unknown `ViewID` is not rejected here; the provider decides.

#[command]
/// Fetches the children of one tree node, or of the root when `ElementHandle`
/// is `None`.
///
/// # Errors
///
/// Returns `"Failed to get children for tree view '<ViewID>': <Error>"` when
/// the tree-view provider refuses the request.
pub async fn GetTreeViewChildren(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	ElementHandle: Option<String>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting TreeView children for '{}', element: {:?}",
		ViewID,
		ElementHandle
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

	match TreeProvider.GetChildren(ViewID.clone(), ElementHandle).await {
		Ok(Children) => Ok(json!(Children)),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to get children for tree view '{}': {}",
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
