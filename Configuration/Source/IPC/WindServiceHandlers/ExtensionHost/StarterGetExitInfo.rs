//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterGetExitInfo
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:getExitInfo`: reports the last observed
//! exit of the Cocoon extension host - `{ code, signal }` from
//! `CocoonManagement::Last_Exit` - or `{ code: null, signal: null }` when the
//! host has not exited.
//!
//! ## What it refuses
//!
//! - Invented exit details: before any exit the fields stay `null`.

use serde_json::{Value, json};

use crate::ProcessManagement::CocoonManagement::Last_Exit;

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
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
