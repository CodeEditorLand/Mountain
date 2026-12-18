//! # Mountain::IPC::WindServiceHandlers::Notification
//!
//! ## What this is
//!
//! Notification command router: dispatches `notification:show`,
//! `:showProgress`, `:updateProgress` and `:endProgress` via
//! `Connective::Routes!` on the `"notification"` log channel.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::UI::{
		NotificationEndProgress::Fn as NotificationEndProgress,
		NotificationShow::Fn as NotificationShow,
		NotificationShowProgress::Fn as NotificationShowProgress,
		NotificationUpdateProgress::Fn as NotificationUpdateProgress,
	},
	dev_log,
};

/// Routes notification commands.
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "notification",

		Rows: {
			Store::Vocabulary::IPC::Notification_Show => Some(NotificationShow(ApplicationHandle.clone(), Arguments).await),

			Store::Vocabulary::IPC::Notification_Show_Progress => Some(
				NotificationShowProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),

			Store::Vocabulary::IPC::Notification_Update_Progress => Some(
				NotificationUpdateProgress(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await,
			),

			Store::Vocabulary::IPC::Notification_End_Progress => Some(
				NotificationEndProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),
		},

		Fallback: None,
	}
}
