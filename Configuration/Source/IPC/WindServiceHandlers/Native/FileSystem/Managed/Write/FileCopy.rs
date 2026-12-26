//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write::FileCopy
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: copies `Arguments[0]`
//!   to `Arguments[1]` via `Writer::Copy(..., false)` and returns `null`.
//! - `MUST NOT` overwrite an existing destination: `Overwrite` is `false`
//!   (mechanism: `Writer::Copy` argument).
//! - Refuses missing or non-string source/destination paths and copy failures
//!   with `"Failed to copy file: <source> -> <destination>"` (mechanism:
//!   `ok_or`/`map_err` on `Result`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today.
//! - Does not create parent directories or decide copy policy; `Writer::Copy`
//!   owns both.

/// Copies `Arguments[0]` to `Arguments[1]` through the run time's `Writer`.
///
/// # Errors
///
/// Returns `Err(String)` when a path argument is missing or not a JSON
/// string, or when `Writer::Copy` fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let source = Arguments
		.get(0)
		.ok_or("Missing source path".to_string())?
		.as_str()
		.ok_or("Source path must be a string".to_string())?;

	let destination = Arguments
		.get(1)
		.ok_or("Missing destination path".to_string())?
		.as_str()
		.ok_or("Destination path must be a string".to_string())?;

	{
		let Eliminated:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

		Eliminated
	}
	.Copy(&PathBuf::from(source), &PathBuf::from(destination), false)
	.await
	.map_err(|e:Error_Common::Enum| {
		format!("Failed to copy file: {} -> {}", source, destination)
	})?;

	dev_log!("vfs-verbose", "copied: {} -> {}", source, destination);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("FileSystem:FileCopy"),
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
