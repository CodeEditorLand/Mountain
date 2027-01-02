//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Notification: notification command router
//!
//! ## Contract
//!
//! - `route(AppHandle, &str, Vec<Value>) -> Option<Result<Value, String>>`:
//!   dispatches `notification:show`, `:showProgress`, `:updateProgress` and
//!   `:endProgress` via `Compositional::Routes!` on the `"notification"` log
//!   channel.
//! - Refuses any other command by returning `None` (mechanism: `Fallback:
//!   None`).
//!
//! ## Limits
//!
//! - Does not implement notification handlers itself; it delegates to the UI
//!   atoms and returns their `Result`.

/// Routes a notification command and returns `Some` with the handler result,
/// or `None` when the command is not one of the four notification methods.
pub(crate) async fn route(
	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "notification",

		Rows: {
			Store::Foundation::Vocabulary::IPC::Notification::Show::Const => Some(NotificationShow(ApplicationHandle.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Notification::Show_Progress::Const => Some(
				NotificationShowProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),

			Store::Foundation::Vocabulary::IPC::Notification::Update_Progress::Const => Some(
				NotificationUpdateProgress(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await,
			),

			Store::Foundation::Vocabulary::IPC::Notification::End_Progress::Const => Some(
				NotificationEndProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),
		},

		Fallback: None,
	}
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::UI::Notification::{
		NotificationEndProgress::Fn as NotificationEndProgress,
		NotificationShow::Fn as NotificationShow,
		NotificationShowProgress::Fn as NotificationShowProgress,
		NotificationUpdateProgress::Fn as NotificationUpdateProgress,
	},
	dev_log,
};
