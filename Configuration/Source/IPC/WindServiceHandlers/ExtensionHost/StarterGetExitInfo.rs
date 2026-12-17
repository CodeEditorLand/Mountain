//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterGetExitInfo
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:getExitInfo`: returns the stub exit-info
//! shape `{ "code": null, "signal": null }` because Cocoon runs while
//! Mountain is alive.
//!
//! ## What it refuses
//!
//! - Real exit details: always `null` code/signal.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	dev_log!("exthost", "extensionHostStarter:getExitInfo");

	Ok(json!({ "code": null, "signal": null }))
}
