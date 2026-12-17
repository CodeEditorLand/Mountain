//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileWriteBinary
//!
//! ## What this is
//!
//! Wire method `file:writeBinary` (active in dispatch): mirrors the read path,
//! writing bytes through the run time's `FileSystemWriter` with create and
//! overwrite flags on.
//!
//! ## What it refuses
//!
//! - Missing/non-string path or content, or write failures: error strings.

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

	let content = Arguments
		.get(1)
		.ok_or("Missing file content".to_string())?
		.as_str()
		.ok_or("File content must be a string".to_string())?;

	let content_bytes = content.as_bytes().to_vec();

	let content_len = content_bytes.len();

	let provider:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

	provider
		.WriteFile(&PathBuf::from(path), content_bytes.clone(), true, true)
		.await
		.map_err(|e:Common::Enum| {
			format!("Failed to write binary file: {}", e)
		})?;

	dev_log!("vfs-verbose", "writeBinary: {} ({} bytes)", path, content_len);

	Ok(Value::Null)
}
