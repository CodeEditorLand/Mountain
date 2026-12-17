//! # Mountain::Command::TreeView::RevealTreeViewItem
//!
//! ## What this is
//!
//! Tauri command `RevealTreeViewItem`: focuses / scrolls to a specific tree
//! item with LSP-shaped `Options` (`select`, `focus`, `expand`, matching
//! `vscode.TreeView.reveal`) and returns `{success: true}`.
//!
//! ## What it refuses
//!
//! - Reveal failures: logged and returned as `"Failed to reveal tree item in
//!   view '<id>': …"`.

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
/// Reveals tree view item.
pub async fn RevealTreeViewItem(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ItemHandle:String,

	Options:Option<Value>,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"revealing item '{}' in view '{}'",
		ItemHandle,
		ViewID
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	let OptionsValue = Options.unwrap_or(json!({}));

	match Environment
		.RevealTreeItem(ViewID.clone(), ItemHandle, OptionsValue)
		.await
	{
		Ok(_) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to reveal tree item in view '{}': {}",
				ViewID, Error
			);

			dev_log!("commands", "error: {}", ErrorMessage);

			Err(ErrorMessage)
		},
	}
}
