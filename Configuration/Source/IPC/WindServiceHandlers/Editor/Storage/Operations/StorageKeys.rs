//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageKeys: storage:keys
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: returns every global storage key
//!   (`true`) as a JSON array of strings.
//! - Refuses provider failures when `GetAllStorage` returns `Err` (mechanism:
//!   `Result` via `Context("storage:keys failed")`).
//! - Refuses non-object storage by returning an empty array (mechanism: `map`
//!   followed by `Default`).
//!
//! ## Limits
//!
//! - Does not return values, only keys.
//! - Does not guarantee key order.
//! - Does not distinguish empty storage from non-object storage.

/// Returns all global storage keys as a JSON array; non-object storage yields
/// an empty array.
///
/// # Errors
///
/// Returns `Err` when the provider fails to read global storage.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	let Storage = M!(RunTime
		.Environment
		.GetAllStorage(true)
		.await
		|> Context("storage:keys failed"))?;

	let Keys:Vec<String> = M!(Storage
		.as_object()
		.map(|O| O.keys().cloned().collect())
		|> Default);

	Ok(json!(Keys))
}

use std::sync::Arc;

use Common::{Storage, Storage::Provider::StorageProviderTrait as _};

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
