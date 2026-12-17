//! # Mountain::IPC::WindServiceHandlers::Storage::StorageKeys
//!
//! ## What this is
//!
//! Wire method `storage:keys`: returns every key in global storage as a JSON
//! array for Wind's storage-debug surfaces and extensions iterating the
//! namespace.
//!
//! ## What it refuses
//!
//! - Storage errors: returned as `"storage:keys failed: …"`; non-object storage
//!   yields an empty array.

use std::sync::Arc;

use CommonLibrary::{Storage, Storage::Provider::Trait as _};
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Storage = RunTime
		.Environment
		.GetAllStorage(true)
		.await
		.map_err(|Error| format!("storage:keys failed: {}", Error))?;

	let Keys:Vec<String> = M!(Storage
		.as_object()
		.map(|O| O.keys().cloned().collect())
		|> Default);

	Ok(json!(Keys))
}
