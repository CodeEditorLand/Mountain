//! # LibraryMountain::Command::TreeView::PersistTreeView: persists tree-view state
//!
//! ## Contract
//!
//! - `PersistTreeView(ApplicationHandle, _State, ViewID) -> Result<Value,
//!   String>`: calls `TreeView::Provider::Trait::PersistTreeViewState(ViewID)`
//!   and answers `{ "state": <persisted state>, "success": true }`.
//! - `MUST` resolve the provider through
//!   `ApplicationRunTime::Environment.Require::<Arc<dyn
//!   TreeView::Provider::Trait>>()`.
//! - Refuses a provider failure with `"Failed to persist tree view '<ViewID>':
//!   <Error>"`, logged and returned (mechanism: `match` on the provider
//!   `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - The contents of the persisted state are the provider's shape; this command
//!   neither defines nor inspects it.
//! - Persistence across process restarts is the provider's responsibility, not
//!   guaranteed here.

#[command]
/// Persists the state of one tree view and returns it as `state`.
///
/// # Errors
///
/// Returns `"Failed to persist tree view '<ViewID>': <Error>"` when the
/// tree-view provider refuses the call.
pub async fn PersistTreeView(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,
) -> Result<Value, String> {
	dev_log!("commands", "persisting TreeView state for '{}'", ViewID);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider: Arc<dyn TreeView::Provider::TreeViewProviderTrait> =
		Environment.Require();

	match TreeProvider.PersistTreeViewState(ViewID.clone()).await {
		Ok(StateValue) => Ok(json!({ "state": StateValue, "success": true })),

		Err(Error) => {
			let ErrorMessage =
				format!("Failed to persist tree view '{}': {}", ViewID, Error);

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
