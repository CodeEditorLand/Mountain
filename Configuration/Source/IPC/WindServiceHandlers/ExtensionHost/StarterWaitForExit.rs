//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterWaitForExit
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:waitForExit`: resolves immediately with
//! the stub exit-info `{code:null,signal:null}` so callers do not hang (Cocoon
//! runs indefinitely while Mountain is alive).
//!
//! ## What it refuses
//!
//! - Waiting for a real exit: always resolves immediately.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	dev_log!("exthost", "extensionHostStarter:waitForExit");

	Ok(json!({ "code": null, "signal": null }))
}
