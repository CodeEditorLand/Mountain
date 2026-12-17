//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileWrite
//!
//! ## What this is
//!
//! Legacy wire method `file:write` (UTF-8 content) through the run time's
//! `FileSystemWriter` trait; not currently wired into dispatch.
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

	let provider:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

	provider
		.WriteFile(
			&PathBuf::from(path),
			content.as_bytes().to_vec(),
			true,
			true,
		)
		.await
		.map_err(|e:Common::Enum| format!("Failed to write file: {}", e))?;

	dev_log!("vfs-verbose", "written: {} ({} bytes)", path, content.len());

	Ok(Value::Null)
}
