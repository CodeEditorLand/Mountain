//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Registration::EmitUnregisteredCommand: mirror unregistered commands to Sky
//!
//! ## Contract
//!
//! - `Payload(CommandIdentifier) -> Value`: builds the
//!   `sky://command/unregister` payload `{ "commandID", "id" }`.
//! - `Fn<R: Runtime>(ApplicationHandle, CommandIdentifier)`: emits that payload
//!   on `sky://command/unregister`; ignores an empty command identifier and
//!   discards emit errors (unregistration already succeeded in Mountain).
//!
//! ## Limits
//!
//! - Best-effort mirror: a failed emit is ignored so callers never fail an
//!   unregistration because the renderer was unavailable.

/// Builds the renderer unregistration payload for one command identifier.
pub fn Payload(CommandIdentifier: &str) -> Value {
	json!({
		"commandID": CommandIdentifier,
		"id": CommandIdentifier,
	})
}

/// Mirrors one unregistered command identifier to the renderer workbench.
pub fn Fn<R: Runtime>(
	ApplicationHandle: &AppHandle<R>,

	CommandIdentifier: &str,
) {
	if CommandIdentifier.is_empty() {
		return;
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		ApplicationHandle,
		"sky://command/unregister",
		Payload(CommandIdentifier),
	);
}

use serde_json::{Value, json};
use tauri::{AppHandle, Runtime};

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn PayloadContainsUnregisteredCommand() {
		let Value = Payload("smoketest.getExtensionHostPidAndBlock");

		assert_eq!(Value["commandID"], "smoketest.getExtensionHostPidAndBlock");

		assert_eq!(Value["id"], "smoketest.getExtensionHostPidAndBlock");
	}
}
