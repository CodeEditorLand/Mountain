//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitEvent: emit a sky:// event
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Channel>, <Payload>) -> Result<(), String>`: emits on
//!   the `main` webview when it exists, otherwise app-wide; maps an emit error
//!   to `Err(String)`.
//!
//! ## Limits
//!
//! - Fire-and-forget; an `Ok(())` does not prove the workbench handled it.

/// Emits one `sky://` event on the `main` webview, or app-wide when it does
/// not exist yet.
pub(super) fn Fn(
	AppHandle: &AppHandle,

	Channel: &str,

	Payload: Value,
) -> Result<(), String> {
	if let Some(MainWindow) = AppHandle.get_webview_window("main") {
		MainWindow
			.emit(Channel, Payload)
			.map_err(|Error| format!("emit '{}': {}", Channel, Error))
	} else {
		AppHandle
			.emit(Channel, Payload)
			.map_err(|Error| format!("emit '{}': {}", Channel, Error))
	}
}

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};
