//! # Mountain::IPC::WindServiceHandlers::Storage::StorageSet
//!
//! ## What this is
//!
//! Wire method `storage:set`: writes one value to workspace-scoped storage
//! (`false`); atomic per key, since concurrent set/get on the same key
//! serialise through the StorageProvider's lock.
//!
//! ## What it refuses
//!
//! - Missing/non-string key or missing value: error strings; provider failures:
//!   `"Failed to set storage item: …"`.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let key = Arguments
		.first()
		.ok_or("Missing storage key".to_string())?
		.as_str()
		.ok_or("Storage key must be a string".to_string())?;

	let value =
		Arguments.get(1).ok_or("Missing storage value".to_string())?.clone();

	let provider:Arc<dyn Storage::Provider::Trait> =
		RunTime.Environment.Require();

	provider
		.UpdateStorageValue(false, key.to_string(), Some(value))
		.await
		.map_err(|Error| format!("Failed to set storage item: {}", Error))?;

	dev_log!("storage", "set: {}", key);

	Ok(Value::Null)
}
