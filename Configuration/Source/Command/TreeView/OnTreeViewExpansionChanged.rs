//! # Mountain::Command::TreeView::OnTreeViewExpansionChanged
//!
//! ## What this is
//!
//! Tauri command `OnTreeViewExpansionChanged`: notifies the provider when a
//! tree node is expanded or collapsed through
//! `TreeView::Provider::Trait::OnTreeNodeExpanded` and answers
//! `{ "success": true }`.
//!
//! ## What it refuses
//!
//! - Provider failures: logged and returned as `"Failed to report tree view
//!   expansion for '<id>': ..."`.

use std::sync::Arc;

use Common::{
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
/// Reports tree node expansion changes.
pub async fn OnTreeViewExpansionChanged(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ElementHandle:String,

	IsExpanded:bool,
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

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let TreeProvider:Arc<dyn TreeView::Provider::Trait> = Environment.Require();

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
