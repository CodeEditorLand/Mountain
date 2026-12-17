//! # Mountain::IPC::WindServiceHandlers::ExtensionHost::StarterStart
//!
//! ## What this is
//!
//! Wire method `extensionHostStarter:start`: returns Cocoon's real PID so
//! debuggers attach to the correct Node.js process, falling back to Mountain's
//! PID only if Cocoon has not spawned yet.
//!
//! ## What it refuses
//!
//! - Spawning: only reports the PID.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	let PID = crate::ProcessManagement::CocoonManagement::GetCocoonPID()
		.unwrap_or_else(std::process::id);

	dev_log!("exthost", "extensionHostStarter:start pid={}", PID);

	Ok(json!({ "pid": PID }))
}
