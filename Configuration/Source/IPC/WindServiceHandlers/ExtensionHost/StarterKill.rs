//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterKill
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:kill`: acknowledged no-op because Cocoon
//! lifecycle is managed by Mountain directly.
//!
//! ## What it refuses
//!
//! - Killing anything: returns `null` without affecting the host.

use serde_json::Value;

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	dev_log!("exthost", "{}", Store::Vocabulary::IPC::Extension_Host_Starter_Kill);

	Ok(Value::Null)
}
