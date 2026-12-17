//! # Mountain::Command::TreeView::RefreshTreeView
//!
//! ## What this is
//!
//! Tauri command `RefreshTreeView`: requests a tree-view refresh, optionally
//! targeting specific item handles (`None` refreshes the whole tree), and
//! returns `{success: true}`.
//!
//! ## What it refuses
//!
//! - Refresh failures: logged and returned as `"Failed to refresh tree view
//!   '<id>': …"`.

use std::sync::Arc;

use CommonLibrary::{TreeView, TreeView::Provider::Trait as _};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, State, Wry, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

#[command]
/// Refreshs tree view.
pub async fn RefreshTreeView(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ItemsToRefresh:Option<Vec<String>>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"refreshing tree view '{}', items: {:?}",
		ViewID,
		ItemsToRefresh
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let RefreshValue:Option<Value> =
		ItemsToRefresh.and_then(|items| serde_json::to_value(items).ok());

	match Environment.RefreshTreeView(ViewID.clone(), RefreshValue).await {
		Ok(_) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage =
				format!("Failed to refresh tree view '{}': {}", ViewID, Error);

			dev_log!("commands", "error: {}", ErrorMessage);

			Err(ErrorMessage)
		},
	}
}
