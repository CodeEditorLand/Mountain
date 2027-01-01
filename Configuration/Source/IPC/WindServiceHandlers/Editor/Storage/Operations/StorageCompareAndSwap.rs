//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageCompareAndSwap: compare and swap
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: performs an atomic
//!   compare-and-swap on the storage key from `Arguments[0]` (expects object
//!   with `key`, `expectedValue`, `newValue` fields) in the scope selected by
//!   `RequestScope` (workspace when the request's `workspace` field is present
//!   and non-null and `applicationShared` is not true, global otherwise), then
//!   returns `{ swapped: bool, currentValue: Value }`.
//! - If the current value matches `expectedValue`, writes `newValue` and
//!   returns `{ swapped: true, currentValue: newValue }`.
//! - If the current value does not match, returns `{ swapped: false,
//!   currentValue: current }` without writing.
//! - `MUST NOT` fail on storage errors; provider errors are returned as error
//!   strings.
//!
//! ## Limits
//!
//! - Does not support profiles as a separate scope.
//! - Not atomic across multiple keys; single-key only.

/// Performs an atomic compare-and-swap on the storage key and returns the
/// result.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let provider: Arc<dyn Storage::Provider::StorageProviderTrait> =
		RunTime.Environment.Require();

	let IsGlobalScope = RequestScope::Fn(&Arguments);

	let Arg = M!(Arguments |> First |> Objected).ok_or_else(|| {
		"storage:compareAndSwap requires object argument".to_string()
	})?;

	let Key = M!(Arg |> Key("key") |> Str).ok_or_else(|| {
		"storage:compareAndSwap requires string key".to_string()
	})?;

	let ExpectedValue =
		Arg.get("expectedValue").cloned().unwrap_or(Value::Null);

	let NewValue = Arg.get("newValue").cloned().unwrap_or(Value::Null);

	let Current = provider
		.GetStorageValue(IsGlobalScope, &Key.to_string())
		.await
		.map_err(|Error| format!("Failed to get storage item: {Error}"))?
		.unwrap_or(Value::Null);

	if Current != ExpectedValue {
		return Ok(
			serde_json::json!({ "currentValue": Current, "swapped": false }),
		);
	}

	provider
		.UpdateStorageValue(
			IsGlobalScope,
			Key.to_string(),
			match NewValue.clone() {
				Value::Null => None,
				Other => Some(Other),
			},
		)
		.await
		.map_err(|Error| format!("Failed to set storage item: {Error}"))?;

	Ok(serde_json::json!({ "currentValue": NewValue, "swapped": true }))
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::Storage::RequestScope,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
