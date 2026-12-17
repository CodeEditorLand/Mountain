//! # Mountain::Command::TreeView::GetTreeViewChildren
//!
//! ## What this is
//!
//! Tauri command `GetTreeViewChildren`: fetches children for a tree node
//! (`ElementHandle = None` returns the root level) through the
//! `TreeView::Provider::Trait` registry.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to get children for
//!   tree view '<id>': …"`.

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
/// Gets tree view children.
pub async fn GetTreeViewChildren(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ElementHandle:Option<String>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting TreeView children for '{}', element: {:?}",
		ViewID,
		ElementHandle
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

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
