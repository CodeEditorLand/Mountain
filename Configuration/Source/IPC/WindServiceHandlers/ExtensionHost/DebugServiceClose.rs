//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::DebugServiceClose
//!
//! ## What this is
//!
//! Wire method `extensionhostdebugservice:close`: emits `sky://exthost/debug-
//! close` then notifies `cocoon-main` with `extensionHost.close` so Cocoon
//! tears down its extension host state.
//!
//! ## What it refuses
//!
//! - Emission failures: logged as warnings; the Cocoon notification result is
//!   discarded and `null` returned.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};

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

	Ok(Value::Null)
}
