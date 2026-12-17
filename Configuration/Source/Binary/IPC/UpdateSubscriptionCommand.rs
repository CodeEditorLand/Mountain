//! # Mountain::Binary::IPC::UpdateSubscriptionCommand
//!
//! ## What this is
//!
//! Tauri command `MountainSubscribeToUpdates`: reads `target` and `subscriber`
//! from `subscription_data` and registers the subscription through
//! `WindAdvancedSync::mountain_subscribe_to_updates`.
//!
//! ## What it refuses
//!
//! - Missing `target` or `subscriber`: `"Missing target"` / `"Missing
//!   subscriber"`; sync failures: error strings.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

/// Subscribe to updates.
///
/// Subscribes a subscriber to receive updates for a target.
///
/// # Arguments
///
/// * `app_handle` - Tauri application handle
/// * `subscription_data` - JSON object with target and subscriber fields
///
/// # Returns
///
/// Returns success JSON or an error string.
///
/// # Errors
///
/// Returns an error if:
/// - Required fields missing
/// - Subscription fails
#[tauri::command]
pub async fn MountainSubscribeToUpdates(
	app_handle:AppHandle,

	subscription_data:Value,
) -> Result<Value, String> {
	let Target = subscription_data["target"]
		.as_str()
		.ok_or_else(|| {
			dev_log!(
				"ipc",
				"error: [IPC] [Sync] Missing target in subscription_data"
			);

			"Missing target"
		})?
		.to_string();

	let Subscriber = subscription_data["subscriber"]
		.as_str()
		.ok_or_else(|| {
			dev_log!(
				"ipc",
				"error: [IPC] [Sync] Missing subscriber in subscription_data"
			);

			"Missing subscriber"
		})?
		.to_string();

	crate::IPC::WindAdvancedSync::mountain_subscribe_to_updates(
		app_handle, Target, Subscriber,
	)
	.await
	.map_err(|Error| {
		dev_log!(
			"ipc",
			"error: [IPC] [Sync] Failed to subscribe to updates: {}",
			Error
		);

		Error.to_string()
	})
	.map(|_| Value::Null)
}
