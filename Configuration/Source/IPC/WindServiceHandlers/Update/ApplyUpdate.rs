//! # Mountain::IPC::WindServiceHandlers::Update::ApplyUpdate
//!
//! ## What this is
//!
//! Wire method `update:applyUpdate`: no-op because Land has no update server.
//!
//! ## What it refuses
//!
//! - Any update action: returns `null`.

use serde_json::Value;

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "update:applyUpdate");

	Ok(Value::Null)
}
