//! # Mountain::IPC::WindServiceHandlers::Update::QuitAndInstall
//!
//! ## What this is
//!
//! Wire method `update:quitAndInstall`: no-op because Land has no update
//! server.
//!
//! ## What it refuses
//!
//! - Quitting or installing: returns `null`.

use serde_json::Value;

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "{}", Store::Vocabulary::IPC::Update_Quit_And_Install);

	Ok(Value::Null)
}
