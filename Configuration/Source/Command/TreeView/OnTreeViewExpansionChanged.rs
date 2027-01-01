//! # LibraryMountain::Command::TreeView::OnTreeViewExpansionChanged: reports a tree node expansion change
//!
//! ## Contract
//!
//! - `OnTreeViewExpansionChanged(ApplicationHandle, _State, ViewID,
//!   ElementHandle, IsExpanded) -> Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::OnTreeNodeExpanded(ViewID, ElementHandle,
//!   IsExpanded)` and answers `{ "success": true }` on `Ok(())`.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to report tree view expansion for
//!   '<ViewID>': <Error>"`, logged and returned (mechanism: `match` on the
//!   provider `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - Whether an unknown `ViewID` or `ElementHandle` is tolerated is the
//!   provider's decision; this command does not check.
//! - Nothing about the node's children is refreshed here.

#[command]
/// Reports a tree node expansion or collapse to the tree-view provider.
///
/// # Errors
///
/// Returns `"Failed to report tree view expansion for '<ViewID>': <Error>"`
/// when the tree-view provider refuses the call.
pub async fn OnTreeViewExpansionChanged(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	ElementHandle: String,

	IsExpanded: bool,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"TreeView '{}' element '{}' expanded={}",
		ViewID,
		ElementHandle,
		IsExpanded
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

	match TreeProvider
		.OnTreeNodeExpanded(ViewID.clone(), ElementHandle, IsExpanded)
		.await
	{
		Ok(()) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to report tree view expansion for '{}': {}",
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
