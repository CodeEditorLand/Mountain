//! # LibraryMountain::Shim::NativeBus::StatusBar: status bar handler
//!
//! ## Contract
//!
//! - `Fn(app_handle, method, params) -> Result<Value, String>`: emits
//!   `sky:statusbar:set` for `statusbar:set` and acknowledges other statusbar
//!   methods.
//!
//! ## Limits
//!
//! - Returns `Err` when the emit fails.

/// Emits `sky:statusbar:set` for `statusbar:set` and acknowledges other
/// statusbar methods.
///
/// # Errors
///
/// Returns `Err` when the emit fails.
pub(super) fn Fn(
	app_handle: &AppHandle,

	method: &str,

	params: &Value,
) -> Result<Value, String> {
	match method {
		"statusbar:set" => {
			dev_log!("nativebus", "statusbar:set emitting to sky");

			M!(app_handle
				.emit("sky:statusbar:set", params.clone())
				|> Text)?;
		},

		_ => {
			dev_log!("nativebus", "statusbar: {} (ack)", method);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Shim:NativeBus",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::dev_log;
