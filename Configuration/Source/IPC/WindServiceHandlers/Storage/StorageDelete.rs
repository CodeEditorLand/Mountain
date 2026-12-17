//! # Mountain::IPC::WindServiceHandlers::Storage::StorageDelete
//!
//! ## What this is
//!
//! Wire method `storage:delete`: deletes a key from the global
//! (cross-workspace) store via `UpdateStorageValue(true, key, None)`, pairing
//! with `StorageKeys`/`StorageGetItems`.
//!
//! ## What it refuses
//!
//! - A missing or non-string key: `"storage:delete requires key as first
//!   argument"`; storage failures: `"storage:delete failed: …"`.

use std::sync::Arc;

use CommonLibrary::{Storage, Storage::Provider::Trait as _};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Key = M!(
		Arguments
			|> First
			|> Texted
			|> Require("storage:delete requires key as first argument")
	)?
	.to_string();

	RunTime
		.Environment
		.UpdateStorageValue(true, Key, None)
		.await
		.map_err(|Error| format!("storage:delete failed: {}", Error))?;

	Ok(Value::Null)
}
