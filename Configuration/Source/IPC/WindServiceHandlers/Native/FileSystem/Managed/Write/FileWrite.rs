//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write::FileWrite
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: writes the UTF-8 bytes
//!   of `Arguments[1]` to `Arguments[0]` via `Writer::WriteFile(path, bytes,
//!   true, true)` and returns `null`.
//! - `MUST` create and overwrite: both flags are `true` (mechanism:
//!   `Writer::WriteFile` arguments).
//! - Refuses a missing or non-string path or content and write failures with
//!   `"Failed to write file: <error>"` (mechanism: `ok_or`/`map_err` on
//!   `Result`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today.
//! - Content must be a JSON string; no VSBuffer forms are accepted.

/// Writes `Arguments[1]` to `Arguments[0]` through the run time's `Writer`.
///
/// # Errors
///
/// Returns `Err(String)` when a path or content argument is missing or not a
/// JSON string, or when `Writer::WriteFile` fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let content = Arguments
		.get(1)
		.ok_or("Missing file content".to_string())?
		.as_str()
		.ok_or("File content must be a string".to_string())?;

	{
		let Eliminated:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

		Eliminated
	}
	.WriteFile(&PathBuf::from(path), content.as_bytes().to_vec(), true, true)
	.await
	.map_err(|e:Error_Common::Enum| format!("Failed to write file: {}", e))?;

	dev_log!("vfs-verbose", "written: {} ({} bytes)", path, content.len());

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New("FileSystem:FileWrite"),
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
