//! # LibraryMountain::Binary::IPC::Message::UpdateSubscriptionCommand: registers a subscriber for updates on a target
//!
//! ## Contract
//!
//! - `MountainSubscribeToUpdates(app_handle, subscription_data) ->
//!   Result<Value, String>`: reads string `target` and `subscriber` from
//!   `subscription_data`, registers the subscription through `WindAdvancedSync`
//!   and returns `Value::Null`.
//! - Refuses a missing or non-string `target` or `subscriber` with `"Missing
//!   target"` or `"Missing subscriber"` (mechanism: `ok_or_else` on `as_str`);
//!   sync failures return error strings (mechanism: `Result`, `map_err`).
//!
//! ## Limits
//!
//! - Does not validate that `target` or `subscriber` refers to an existing
//!   entity.

/// Registers a subscriber for updates on a target and returns `null`.
///
/// # Errors
///
/// Returns an error if `target` or `subscriber` is missing or not a string, or
/// if subscription registration fails.
#[tauri::command]
pub async fn MountainSubscribeToUpdates(
	app_handle: AppHandle,

	subscription_data: Value,
) -> Result<Value, String> {
	crate::IPC::WindAdvancedSync::Commands::MountainSubscribeToUpdates::mountain_subscribe_to_updates(
		app_handle,

		subscription_data["target"]
			.as_str()
			.ok_or_else(|| {
				dev_log!(
					"ipc",

					"error: [IPC] [Sync] Missing target in subscription_data"
				);

				"Missing target"
			})?
			.to_string(),

		subscription_data["subscriber"]
			.as_str()
			.ok_or_else(|| {
				dev_log!(
					"ipc",

					"error: [IPC] [Sync] Missing subscriber in \
					 subscription_data"
				);

				"Missing subscriber"
			})?
			.to_string(),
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

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;
