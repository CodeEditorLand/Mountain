//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterGetExitInfo: `extensionHostStarter:getExitInfo` handler
//!
//! ## Contract
//!
//! - `Fn(_Arguments) -> Result<Value, String>`: answers the last observed
//!   Cocoon exit as `{ "code", "signal" }`, or both `null` when the host has
//!   not exited.
//! - `MUST NOT` invent exit details before any exit (mechanism: `Option`
//!   match).
//!
//! ## Limits
//!
//! - Reports only the last observed exit.
//! - Never returns `Err` and ignores `_Arguments`.

/// Returns the last observed Cocoon exit code and signal, or nulls.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	dev_log!("exthost", "extensionHostStarter:getExitInfo");

	match Last_Exit() {
		Some((Code, Signal)) => {
			Ok(json!({
				"code": Code,
				"signal": Signal,
			}))
		},

		None => Ok(json!({ "code": null, "signal": null })),
	}
}

use serde_json::{Value, json};

use crate::ProcessManagement::CocoonManagement::State::Last_Exit::Fn as Last_Exit;
