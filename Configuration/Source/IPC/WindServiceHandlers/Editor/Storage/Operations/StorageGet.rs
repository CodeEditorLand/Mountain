//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageGet: storage:get
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads the string
//!   key `Arguments[0]` from workspace storage (`false`) and returns the stored
//!   value, or `null` when the key is missing.
//! - `MUST` return `null` without querying the provider while
//!   `MementoWorkSpaceStorage` is empty.
//! - Refuses a missing or non-string key when `Arguments[0]` is absent or not a
//!   string (mechanism: `Result` via `ok_or`).
//! - Refuses provider failures when `GetStorageValue` returns `Err` (mechanism:
//!   `Result` via `Context("Failed to get storage item")`).
//!
//! ## Limits
//!
//! - Does not distinguish a missing key from a stored JSON `null`.
//! - Does not check scopes other than workspace.

/// Reads the workspace-scoped value for `Arguments[0]`.
///
/// # Errors
///
/// Returns `Err` when the key is missing or not a string, or when the
/// provider fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let key = Arguments
		.first()
		.ok_or("Missing storage key".to_string())?
		.as_str()
		.ok_or("Storage key must be a string".to_string())?;

	// Boot short-circuit. On first boot VS Code queries storage multiple
	// times synchronously before any data has been written. When the store is
	// empty, every `GetStorageValue` call goes through the full trait dispatch
	// even though the key cannot exist yet. Check the in-memory cache directly;
	// if no entries are present for the workspace scope, return Null
	// immediately.
	#[cfg(not(feature = "ReactorMementos"))]
	let WorkSpaceStorageEmpty = RunTime
		.Environment
		.ApplicationState
		.Configuration
		.MementoWorkSpaceStorage
		.is_empty();

	#[cfg(feature = "ReactorMementos")]
	let WorkSpaceStorageEmpty = RunTime
		.Environment
		.ApplicationState
		.Configuration
		.MementoWorkSpaceStorage
		.IsEmpty();

	if WorkSpaceStorageEmpty {
		dev_log!("storage", "get: {} (empty-store short-circuit)", key);

		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Storage:StorageGet",
			),
		);
	}

	let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
		RunTime.Environment.Require();

	let value = M!(provider
		.GetStorageValue(false, key)
		.await
		|> Context("Failed to get storage item"))?;

	dev_log!("storage", "get: {}", key);

	// Return JSON null for missing keys. VS Code's storage clients use
	// `value ?? defaultValue` which treats null and undefined identically,
	// so null is the correct sentinel for "key not set".
	Ok(value.unwrap_or(Value::Null))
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
