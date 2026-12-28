//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write::FileMkdir
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: creates `Arguments[0]`
//!   via `Writer::CreateDirectory(path, recursive)` and returns `null`.
//! - `Recursive` defaults to `true` when `Arguments[1]` is absent or not a bool
//!   (mechanism: `and_then(as_bool).unwrap_or(true)`).
//! - Refuses a missing or non-string path and create failures with `"Failed to
//!   create directory: <error>"` (mechanism: `ok_or`/`map_err` on `Result`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today.
//! - A non-bool second argument silently falls back to recursive.

/// Creates `Arguments[0]` through the run time's `Writer`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Writer::CreateDirectory` fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let path = Arguments
		.get(0)
		.ok_or("Missing directory path".to_string())?
		.as_str()
		.ok_or("Directory path must be a string".to_string())?;

	let recursive = (Arguments)
		.get(1)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(true);

	{
		let Eliminated:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

		Eliminated
	}
	.CreateDirectory(&PathBuf::from(path), recursive)
	.await
	.map_err(|e:Error_Common::Enum| {
		format!("Failed to create directory: {}", e)
	})?;

	dev_log!("vfs-verbose", "mkdir: {} (recursive: {})", path, recursive);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("FileSystem:FileMkdir"),
	)
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	FileSystem::Writer,
};

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
