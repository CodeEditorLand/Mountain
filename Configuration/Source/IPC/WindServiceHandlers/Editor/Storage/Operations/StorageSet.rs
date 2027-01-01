//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageSet: storage:set
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: writes
//!   `Arguments[1]` under string key `Arguments[0]` in workspace storage
//!   (`false`) and returns `null`.
//! - Refuses a missing or non-string key when `Arguments[0]` is absent or not a
//!   string (mechanism: `Result` via `ok_or`).
//! - Refuses a missing value when `Arguments[1]` is absent (mechanism: `Result`
//!   via `ok_or`).
//! - Refuses provider failures when `UpdateStorageValue` returns `Err`
//!   (mechanism: `Result` via `Context("Failed to set storage item")`).
//!
//! ## Limits
//!
//! - Does not validate the value shape; any JSON value is accepted.
//! - Does not guarantee durability beyond the provider's debounced write.
//! - Per-key serialization is the provider's responsibility, not this
//!   handler's.

/// Writes one workspace-scoped storage value and returns `null`.
///
/// # Errors
///
/// Returns `Err` when the key or value is missing, the key is not a string,
/// or the provider fails to write.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let key = Arguments
		.first()
		.ok_or("Missing storage key".to_string())?
		.as_str()
		.ok_or("Storage key must be a string".to_string())?;

	let value =
		Arguments.get(1).ok_or("Missing storage value".to_string())?.clone();

	let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
		RunTime.Environment.Require();

	M!(provider
		.UpdateStorageValue(false, key.to_string(), Some(value))
		.await
		|> Context("Failed to set storage item"))?;

	dev_log!("storage", "set: {}", key);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Storage:StorageSet",
		),
	)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
