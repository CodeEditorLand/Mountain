//! # LibraryMountain::Command::TreeView::RestoreTreeView: restores tree-view state
//!
//! ## Contract
//!
//! - `RestoreTreeView(ApplicationHandle, _State, ViewID, StateValue) ->
//!   Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::RestoreTreeViewState(ViewID, StateValue)` and
//!   answers `{ "success": true }` on `Ok(())`.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to restore tree view '<ViewID>':
//!   <Error>"`, logged and returned (mechanism: `match` on the provider
//!   `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - `StateValue` is forwarded unvalidated; a shape the provider does not
//!   recognise is the provider's refusal, not this command's.
//! - When a view is recreated or a workspace reloads is the caller's trigger;
//!   this command only applies the state it is given.

#[command]
/// Applies previously persisted state to one tree view.
///
/// # Errors
///
/// Returns `"Failed to restore tree view '<ViewID>': <Error>"` when the
/// tree-view provider refuses the call.
pub async fn RestoreTreeView(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	StateValue: Value,
) -> Result<Value, String> {
	dev_log!("commands", "restoring TreeView state for '{}'", ViewID);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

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
