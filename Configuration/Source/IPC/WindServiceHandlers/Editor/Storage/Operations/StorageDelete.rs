//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageDelete: delete a global storage key
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`:
//!   deletes the global-scope key from slot 0 via `UpdateStorageValue(true,
//!   key, None)` and returns `null`.
//! - Refuses `Fn` ... `Arguments` ... when slot 0 is missing or not a string:
//!   `Err("storage:delete requires key as first argument")` (mechanism: `M!`
//!   `Require` on `Result`); storage failures return `Err("storage:delete
//!   failed: ...")` (mechanism: `Context` on `Result`).
//!
//! ## Limits
//!
//! - Does not check that the key existed; deletes only from global storage.

/// Deletes the global-storage key from slot 0 and returns JSON `null`.
///
/// # Errors
///
/// Returns `Err` when the first argument is missing or not a string, or when
/// the storage provider update fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Key = M!(
		Arguments
			|> First
			|> Texted
			|> Require("storage:delete requires key as first argument")
	)?
	.to_string();

	M!(RunTime
		.Environment
		.UpdateStorageValue(true, Key, None)
		.await
		|> Context("storage:delete failed"))?;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Storage:StorageDelete",
		),
	)
}

use std::sync::Arc;

use Common::{Storage, Storage::Provider::StorageProviderTrait as _};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
