//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterCreate
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:createExtensionHost`: allocates a stub
//! extension-host ID (`"1"`) for VS Code's starter protocol.
//!
//! ## What it refuses
//!
//! - Real extension-host creation: returns the stub id without spawning.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	dev_log!("exthost", "extensionHostStarter:createExtensionHost");

	Ok(json!({ "id": "1" }))
}
