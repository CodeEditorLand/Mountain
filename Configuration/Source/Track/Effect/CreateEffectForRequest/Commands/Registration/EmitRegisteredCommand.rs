//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Registration::EmitRegisteredCommand: mirror registered commands to Sky
//!
//! ## Contract
//!
//! - `Payload(CommandIdentifier) -> Value`: builds the `sky://command/register`
//!   payload `{ "commands": [{ "commandID", "id", "kind": "command" }] }`.
//! - `Fn<R: Runtime>(ApplicationHandle, CommandIdentifier)`: emits that payload
//!   on `sky://command/register`; ignores an empty command identifier and
//!   discards emit errors (registration already succeeded in Mountain).
//!
//! ## Limits
//!
//! - Best-effort mirror: a failed emit is ignored so callers never fail a
//!   command registration because the renderer was unavailable.

/// Builds the renderer registration payload for one command identifier.
pub fn Payload(CommandIdentifier: &str) -> Value {
	json!({
		"commands": [{
			"commandID": CommandIdentifier,
			"id": CommandIdentifier,
			"kind": "command",
		}],
	})
}

/// Mirrors one registered command identifier to the renderer workbench.
pub fn Fn<R: Runtime>(
	ApplicationHandle: &AppHandle<R>,

	CommandIdentifier: &str,
) {
	if CommandIdentifier.is_empty() {
		return;
	}

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		ApplicationHandle,
		"sky://command/register",
		Payload(CommandIdentifier),
	);
}

use serde_json::{Value, json};
use tauri::{AppHandle, Runtime};

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn PayloadContainsRegisteredCommand() {
		let Value = Payload("smoketest.getExtensionHostPidAndBlock");

		assert_eq!(
			Value["commands"][0]["commandID"],
			"smoketest.getExtensionHostPidAndBlock"
		);

		assert_eq!(
			Value["commands"][0]["id"],
			"smoketest.getExtensionHostPidAndBlock"
		);

		assert_eq!(Value["commands"][0]["kind"], "command");
	}
}
