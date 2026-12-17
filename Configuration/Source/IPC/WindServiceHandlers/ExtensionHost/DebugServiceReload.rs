//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceReload
//!
//! ## What this is
//!
//! Wire method `extensionhostdebugservice:reload`: emits `sky://exthost/debug-
//! reload` so Wind can tear down caches before a fresh Cocoon spawn, then
//! notifies `cocoon-main` with `extensionHost.reload` so Cocoon reinitialises.
//!
//! ## What it refuses
//!
//! - Emission failures: logged as warnings; the notification result is
//!   discarded and `null` returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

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

	Ok(Value::Null)
}
