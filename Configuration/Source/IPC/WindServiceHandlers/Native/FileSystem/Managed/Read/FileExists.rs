//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Read::FileExists
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: probes `Arguments[0]`
//!   with `Reader::StatFile` and returns a JSON boolean.
//! - `MUST NOT` distinguish missing from other probe failures: any `StatFile`
//!   error yields `false` (mechanism: `.is_ok()`).
//! - Refuses a missing or non-string path as `Err(String)` (mechanism:
//!   `ok_or`/`Result`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today.
//! - A permission or I/O error reads as `false`; metadata is discarded.

/// Reports whether `Arguments[0]` exists by probing the run time's `Reader`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string; a failed probe is reported as `false` instead of an error.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let provider:Arc<dyn Reader::Trait> = RunTime.Environment.Require();

	let exists = provider.StatFile(&PathBuf::from(path)).await.is_ok();

	dev_log!("vfs-verbose", "exists: {} = {}", path, exists);

	Ok(json!(exists))
}

use std::{path::PathBuf, sync::Arc};

use Common::{Environment::Requires::Trait as _, FileSystem::Reader};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
