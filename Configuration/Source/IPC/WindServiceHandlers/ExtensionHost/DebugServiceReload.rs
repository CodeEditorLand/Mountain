//! Wire method: `extensionhostdebugservice:reload`.
//! Emits `sky://exthost/debug-reload` so Wind can tear down caches before
//! a fresh Cocoon spawn, then notifies Cocoon so it can reinitialize.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter};
use CommonLibrary::IPC::SkyEvent;

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	crate::dev_log!("exthost", "extensionhostdebugservice:reload");

	match ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugReload.AsStr(), json!({}))
	{
		Err(Error) => {
			crate::dev_log!(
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
