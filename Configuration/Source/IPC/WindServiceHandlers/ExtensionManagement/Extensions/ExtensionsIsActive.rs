//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsIsActive: report whether an extension is present
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `extensions:isActive(id)`; returns `true` when `GetExtension(id)` finds a
//!   scanned extension, `false` otherwise.
//! - Refuses a missing or non-string first argument by returning
//!   `"extensions:isActive requires string id as first argument"` (mechanism:
//!   `Option`/`ok_or_else`).
//! - Refuses a lookup failure by returning `"extensions:isActive failed: ..."`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reports presence in the scanner registry, not whether Cocoon has actually
//!   run `activate()` for the extension.

/// Returns whether an extension id is present in the scanner registry.
///
/// # Errors
///
/// Returns an error string when the id argument is missing or not a string, or
/// when the extension lookup fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	Ok(json!(
		RunTime
			.Environment
			.GetExtension(
				Arguments
					.first()
					.and_then(|V| V.as_str())
					.ok_or_else(|| {
						"extensions:isActive requires string id as first \
						 argument"
							.to_string()
					})?
					.to_string()
			)
			.await
			.map_err(|Error| {
				format!("extensions:isActive failed: {}", Error)
			})?
			.is_some()
	))
}

use std::sync::Arc;

use Common::{
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
};
use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
