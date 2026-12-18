//! # Mountain::IPC::WindServiceHandlers::Update::IsLatestVersion
//!
//! ## What this is
//!
//! Wire method `update:isLatestVersion`: always returns `true` because Land
//! has no update server.
//!
//! ## What it refuses
//!
//! - Any outdated-version result: always `true`.

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	dev_log!("update", "{}", Store::Vocabulary::IPC::Update_Is_Latest_Version);

	Ok(json!(true))
}
