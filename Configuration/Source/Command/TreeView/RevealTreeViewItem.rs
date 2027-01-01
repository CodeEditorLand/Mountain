//! # LibraryMountain::Command::TreeView::RevealTreeViewItem: reveals one tree item
//!
//! ## Contract
//!
//! - `RevealTreeViewItem(ApplicationHandle, _State, ViewID, ItemHandle,
//!   Options) -> Result<Value, String>`: calls
//!   `TreeView::Provider::Trait::RevealTreeItem(ViewID, ItemHandle, <options>)`
//!   and answers `{ "success": true }` on `Ok(_)`.
//! - `<options>` is `Options` verbatim when `Some`, and `{}` when `None`.
//! - Refuses a provider failure with `"Failed to reveal tree item in view
//!   '<ViewID>': <Error>"`, logged and returned (mechanism: `match` on the
//!   provider `Result`).
//!
//! ## Limits
//!
//! - `_State` is unused; the runtime is read from
//!   `ApplicationHandle.state::<Arc<ApplicationRunTime>>()`.
//! - The option key set is the renderer's contract; this command forwards it
//!   without checking any key.
//! - Whether an unknown `ViewID` or `ItemHandle` is tolerated is the provider's
//!   decision.

#[command]
/// Reveals one tree item, forwarding the reveal options to the provider.
///
/// # Errors
///
/// Returns `"Failed to reveal tree item in view '<ViewID>': <Error>"` when the
/// tree-view provider refuses the call.
pub async fn RevealTreeViewItem(
	ApplicationHandle:AppHandle<Wry>,

	_State:State<'_, Arc<ApplicationState>>,

	ViewID:String,

	ItemHandle:String,

	Options:Option<Value>,
) -> Result<Value, String> {

	Hosted::Diagnostic_Verbose!(
		Hosted::Diagnostic::Code::MountainCommandProgress,

		"revealing item '{}' in view '{}'",

		ItemHandle,

		ViewID;
		"command" => "tree-view.reveal",

		"itemHandle" => &ItemHandle,

		"viewID" => &ViewID
	);

	let RunTime =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	let Environment:Arc<MountainEnvironment> = RunTime.Environment.clone();

	match Environment
		.RevealTreeItem(
			ViewID.clone(),

			ItemHandle,

			Options.unwrap_or(json!({})),
		)
		.await
	{
		Ok(_) => Ok(json!({ "success": true })),

		Err(Error) => {
			let ErrorMessage = format!(
				"Failed to reveal tree item in view '{}': {}",

				ViewID, Error
			);

			Hosted::Diagnostic_Log!(
				Hosted::Diagnostic::Code::MountainCommandTreeViewRevealFailed,

				"{}",

				ErrorMessage;
				"command" => "tree-view.reveal",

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
