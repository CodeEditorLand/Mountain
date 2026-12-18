//! # Mountain::IPC::WindServiceHandlers::Update::DownloadUpdate
//!
//! ## What this is
//!
//! Wire method `update:downloadUpdate`: no-op because Land has no update
//! server.
//!
//! ## What it refuses
//!
//! - Any download: returns `null`.

use serde_json::Value;

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "{}", Store::Vocabulary::IPC::Update_Download_Update);

	Ok(Value::Null)
}
