//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extensions::ExtensionsGetAll: return raw extension manifests
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `extensions:getAll`; returns every scanned extension's raw manifest as a
//!   JSON array.
//! - `MUST` return the manifests unreshaped; `ExtensionsGetInstalled` owns the
//!   workbench-shaped `ILocalExtension` view.
//! - Refuses a `GetExtensions` failure by returning `"extensions:getAll failed:
//!   ..."` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not filter, paginate or reshape extensions; it logs a 300-character
//!   preview of the first manifest only for diagnostics.

/// Returns every scanned extension's raw manifest as a JSON array.
///
/// # Errors
///
/// Returns an error string prefixed `extensions:getAll failed` when the
/// extension registry cannot be read.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	let Extensions = M!(RunTime
		.Environment
		.GetExtensions()
		.await
		|> Context("extensions:getAll failed"))?;

	dev_log!(
		"extensions",

		"extensions:getAll returning {} extensions",

		Extensions.len()
	);

	match Extensions.first() {
		Some(First) => {
			dev_log!(
				"extensions",

				"extensions:getAll sample: {}",

				M!(serde_json::to_string(First) |> Default)
					.chars()
					.take(300)
					.collect::<String>()
			);
		},

		None => {},
	}

	Ok(json!(Extensions))
}

use std::sync::Arc;

use Common::{ExtensionManagement, ExtensionManagement::ContractExtensionManagement as _};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
