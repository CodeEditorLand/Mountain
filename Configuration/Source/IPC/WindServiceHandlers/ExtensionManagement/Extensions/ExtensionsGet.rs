//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGet: one
//! extension by id
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: reads a string id from `Arguments[0]`, asks
//!   `Environment::GetExtension` for it and returns the manifest, or
//!   `Value::Null` when the id is not in the scanner's registry.
//! - Refuses a missing or non-string first argument with `"extensions:get
//!   requires string id as first argument"` and a lookup failure with
//!   `"extensions:get failed: <cause>"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate the `<publisher>.<name>` shape of the id.
//! - A missing extension is `Value::Null`, not an error.

/// Returns the manifest for the id in `Arguments[0]`, or `Value::Null`.
///
/// # Errors
/// Returns a parameter error when the first argument is not a string, or
/// `"extensions:get failed: <cause>"` when the lookup fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or_else(|| {
			"extensions:get requires string id as first argument".to_string()
		})?
		.to_string();

	let Extension = M!(RunTime
		.Environment
		.GetExtension(ID)
		.await
		|> Context("extensions:get failed"))?;

	Ok(Extension.unwrap_or(Value::Null))
}

use std::sync::Arc;

use Common::{
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
