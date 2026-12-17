//! # Mountain::IPC::WindServiceHandlers::Notification::Router
//!
//! ## What this is
//!
//! Notification command router: dispatches `notification:show`,
//! `:showProgress`, `:updateProgress` and `:endProgress` via
//! `Backplane::Routes!` on the `"notification"` log channel.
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
	Backplane::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "notification",

		Rows: {
			"notification:show" => Some(NotificationShow(ApplicationHandle.clone(), Arguments).await),

			"notification:showProgress" => Some(
				NotificationShowProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),

			"notification:updateProgress" => Some(
				NotificationUpdateProgress(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await,
			),

			"notification:endProgress" => Some(
				NotificationEndProgress(ApplicationHandle.clone(), Arguments)
					.await,
			),
		},

		Fallback: None,
	}
}
