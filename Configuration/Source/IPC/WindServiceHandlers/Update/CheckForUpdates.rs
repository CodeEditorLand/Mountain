//! # Mountain::IPC::WindServiceHandlers::Update::CheckForUpdates
//!
//! ## What this is
//!
//! Wire method `update:checkForUpdates`: no-op because Land has no update
//! server.
//!
//! ## What it refuses
//!
//! - Any update check: returns `null`.

use serde_json::Value;

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "{}", Store::Vocabulary::IPC::Update_Check_For_Updates);

	Ok(Value::Null)
}
