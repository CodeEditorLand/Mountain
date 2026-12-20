//! # Mountain::IPC::WindServiceHandlers::Search::FindFiles: find workspace files
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>, Vec<Value>) -> Result<Value, String>`:
//!   delegates to `Workspace::Provider::Trait::FindFilesInWorkSpace` with
//!   include/exclude patterns, max results, ignore-files (default `true`) and
//!   follow-symlinks flags, returning URI strings as a JSON array.
//! - `MUST` default ignore-files to `true` and follow-symlinks to `false`.
//! - Refuses `Fn` ... `Arguments` ... when slot 0 is missing:
//!   `Err("search:findFiles requires include pattern in slot 0")` (mechanism:
//!   `Option::ok_or_else` on `Result`); provider errors are stringified
//!   (mechanism: `Result::map_err`).
//!
//! ## Limits
//!
//! - Does not validate the include/exclude pattern types; values are forwarded
//!   as JSON.
//! - Does not check that the provider returns sorted or deduplicated URIs.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
		ArgBool,
		ArgBoolTrue,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Finds workspace files for the include/exclude patterns in the argument
/// slots and returns matching URIs as a JSON array of strings.
///
/// # Errors
///
/// Returns `Err` when slot 0 (the include pattern) is missing or when the
/// workspace provider returns an error.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	use Common::{Workspace, Workspace::Provider::Trait as _};

	let IncludePattern = Arguments.first().cloned().ok_or_else(|| {
		"search:findFiles requires include pattern in slot 0".to_string()
	})?;

	let ExcludePattern = Arguments.get(1).cloned().filter(|V| !V.is_null());

	let MaxResults =
		Arguments.get(2).and_then(|V| V.as_u64()).map(|N| N as usize);

	let UseIgnoreFiles = ArgBoolTrue(&Arguments, 3);

	let FollowSymlinks = ArgBool(&Arguments, 4);

	dev_log!(
		"search",

		"search:fileSearch delegating to \
		 WorkspaceProvider::FindFilesInWorkSpace (ignore={}, symlinks={})",
		UseIgnoreFiles,

		FollowSymlinks
	);

	Ok(json!(
		RunTime
			.Environment
			.FindFilesInWorkSpace(
				IncludePattern,

				ExcludePattern,

				MaxResults,

				UseIgnoreFiles,

				FollowSymlinks,
			)
			.await
			.map_err(|Error| Error.to_string())?
			.into_iter()
			.map(|U| U.to_string())
			.collect::<Vec<_>>()
	))
}
