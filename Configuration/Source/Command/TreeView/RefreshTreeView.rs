//! # LibraryMountain::Command::TreeView::RefreshTreeView: requests a tree-view refresh
//!
//! ## Contract
//!
//! - `RefreshTreeView(ApplicationHandle, _State, ViewID, ItemsToRefresh) ->
//!   Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::RefreshTreeView(ViewID, <items>)` and answers
//!   `{ "success": true }` on `Ok(_)`.
//! - `ItemsToRefresh` is forwarded as a JSON array of handles when `Some`, and
//!   as `None` when absent.
//! - Refuses a provider failure with `"Failed to refresh tree view '<ViewID>':
//!   <Error>"`, logged and returned (mechanism: `match` on the provider
//!   `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - What `None` means (whole-tree refresh or no-op) is the provider's
//!   decision; this command only forwards the absence.
//! - A serialisation failure of `ItemsToRefresh` is silently downgraded to
//!   `None` rather than refused (mechanism: `serde_json::to_value(..).ok()`).

#[command]
/// Requests a refresh of one tree view, optionally for specific item handles.
///
/// # Errors
///
/// Returns `"Failed to refresh tree view '<ViewID>': <Error>"` when the
/// tree-view provider refuses the call.
pub async fn RefreshTreeView(
	ApplicationHandle: AppHandle<Wry>,

	_State: State<'_, Arc<ApplicationState>>,

	ViewID: String,

	ItemsToRefresh: Option<Vec<String>>,
) -> Result<Value, String> {
	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainCommandProgress,

		"refreshing tree view '{}', items: {:?}",

		ViewID,

		ItemsToRefresh;
		"command" => "tree-view.refresh",

		"viewID" => &ViewID
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment: Arc<MountainEnvironment> = RunTime.Environment.clone();

	match Environment
		.RefreshTreeView(ViewID.clone(), {
			let Eliminated: Option<Value> = ItemsToRefresh
				.and_then(|items| serde_json::to_value(items).ok());

			Eliminated
		})
		.await
	{
		Ok(_) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage =
				format!("Failed to refresh tree view '{}': {}", ViewID, Error);

			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainCommandTreeViewRefreshFailed,

				"{}",

				ErrorMessage;
				"command" => "tree-view.refresh",

				"error" => &ErrorMessage,

				"viewID" => &ViewID
			);

			Err(ErrorMessage)
		},
	}
}

use std::sync::Arc;

use Common::{TreeView, TreeView::Provider::TreeViewProviderTrait as _};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
