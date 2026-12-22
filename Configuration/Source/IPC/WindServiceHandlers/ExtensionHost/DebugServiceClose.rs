//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceClose: `extensionhostdebugservice:close` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<Value, String>`: emits
//!   `sky://exthost/debug-close`, notifies `cocoon-main` with
//!   `extensionHost.close` and answers `null`.
//! - Refuses nothing at the `Result` level: emit and notification failures are
//!   logged or discarded (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not await or verify Cocoon's handling of the notification.
//! - Never returns `Err`.

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

/// Emits the debug-close event and tells Cocoon to close its extension host.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	dev_log!("exthost", "extensionhostdebugservice:close");

	match ApplicationHandle.emit("sky://exthost/debug-close", json!({})) {
		Err(Error) => {
			dev_log!(
				"exthost",

				"warn: extensionhostdebugservice:close emit failed: {}",

				Error
			);
		},

		Ok(_) => {},
	}

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"extensionHost.close".to_string(),

		json!({}),
	)
	.await;

	Store::Discard::Ack(Store::Discard::Reason::New(
		"ExtensionHost:DebugServiceClose",
	))
}
