//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Read::FileReaddir
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: reads `Arguments[0]`
//!   via `Reader::ReadDirectory` and returns the entries as JSON.
//! - Refuses a missing or non-string path and read failures with `"Failed to
//!   read directory: <error>"` (mechanism: `M!` `Context` + `?`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today; the native `file:readdir` handler
//!   serves that wire name.
//! - Returns raw `(name, type)` pairs from `Reader::ReadDirectory`, not VS Code
//!   `FileType` numbers.

/// Lists `Arguments[0]` through the run time's `Reader`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Reader::ReadDirectory` fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let path = Arguments
		.get(0)
		.ok_or("Missing directory path".to_string())?
		.as_str()
		.ok_or("Directory path must be a string".to_string())?;

	let provider:Arc<dyn Reader::Trait> = RunTime.Environment.Require();

	let entries = M!(provider
		.ReadDirectory(&PathBuf::from(path))
		.await
		|> Context("Failed to read directory"))?;

	dev_log!(
		"vfs-verbose",

		"readdir_legacy: {} ({} entries)",

		path,

		entries.len()
	);

	Ok(json!(entries))
}

use std::{path::PathBuf, sync::Arc};

use Common::{Environment::Requires::Trait as _, FileSystem::Reader};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
