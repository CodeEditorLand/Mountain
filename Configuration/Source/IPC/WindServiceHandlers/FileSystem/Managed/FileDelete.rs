//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileDelete
//!
//! ## What this is
//!
//! Legacy wire method `file:delete` through the run time's `Writer` trait:
//! non-recursive, non-trash (`Delete(path, false, false)`).
//!
//! ## What it refuses
//!
//! - Missing/non-string path or delete failures: returned as error strings.

use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	FileSystem::Writer,
};
use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let provider:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

	provider
		.Delete(&PathBuf::from(path), false, false)
		.await
		.map_err(|e:Common::Enum| format!("Failed to delete file: {}", e))?;

	dev_log!("vfs-verbose", "deleted: {}", path);

	Ok(Value::Null)
}
