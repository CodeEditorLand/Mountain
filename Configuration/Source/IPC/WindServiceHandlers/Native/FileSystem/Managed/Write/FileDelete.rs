//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write::FileDelete
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: deletes `Arguments[0]`
//!   via `Writer::Delete(path, false, false)` and returns `null`.
//! - `MUST NOT` recurse or move to trash: both flags are `false` (mechanism:
//!   `Writer::Delete` arguments).
//! - Refuses a missing or non-string path and delete failures with `"Failed to
//!   delete file: <error>"` (mechanism: `ok_or`/`map_err` on `Result`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today.
//! - Does not decide delete semantics beyond the two flags; `Writer::Delete`
//!   owns them.

/// Deletes `Arguments[0]` through the run time's `Writer`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Writer::Delete` fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	{
		let Eliminated:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

		Eliminated
	}
	.Delete(&PathBuf::from(path), false, false)
	.await
	.map_err(|e:Error_Common::Enum| format!("Failed to delete file: {}", e))?;

	dev_log!("vfs-verbose", "deleted: {}", path);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"FileSystem:FileDelete",
		),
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
