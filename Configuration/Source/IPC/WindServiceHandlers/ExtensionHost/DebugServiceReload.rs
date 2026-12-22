//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceReload: `extensionhostdebugservice:reload` handler
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Result<Value, String>`: emits the
//!   `ExtHostDebugReload` Sky event, notifies `cocoon-main` with
//!   `extensionHost.reload` and answers `null`.
//! - Refuses nothing at the `Result` level: emit and notification failures are
//!   logged or discarded (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not await or verify Cocoon's reload.
//! - Never returns `Err`.

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter};

use Common::IPC::SkyEvent;

/// Emits the debug-reload event and tells Cocoon to reload its extension
/// host.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	dev_log!("exthost", "extensionhostdebugservice:reload");

	match ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugReload.AsStr(), json!({}))

	{
		Err(Error) => {
			dev_log!(
				"exthost",

				"warn: extensionhostdebugservice:reload emit failed: {}",

				Error
			);
		},

		Ok(_) => {},
	}

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"extensionHost.reload".to_string(),

		json!({}),
	)
	.await;

	Store::Discard::Ack(Store::Discard::Reason::New(
		"ExtensionHost:DebugServiceReload",
	))
}
