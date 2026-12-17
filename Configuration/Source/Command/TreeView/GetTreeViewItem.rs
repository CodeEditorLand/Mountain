//! # Mountain::Command::TreeView::GetTreeViewItem
//!
//! ## What this is
//!
//! Tauri command `GetTreeViewItem`: fetches a single tree item's metadata
//! (label, icon, description, command, contextValue) by view id and element
//! handle via the `TreeView::Provider::Trait` registry.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to get tree item for
//!   view '<id>': …"`.

use std::sync::Arc;

use CommonLibrary::{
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
/// Gets tree view item.
pub async fn GetTreeViewItem(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ElementHandle:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting TreeView item for '{}', element: {}",
		ViewID,
		ElementHandle
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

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
