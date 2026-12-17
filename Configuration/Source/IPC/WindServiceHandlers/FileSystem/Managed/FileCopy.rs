//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileCopy
//!
//! ## What this is
//!
//! Legacy wire method `file:copy` through the run time's `Writer` trait:
//! non-overwriting (`Copy(source, destination, false)`).
//!
//! ## What it refuses
//!
//! - Missing/non-string paths: error strings; copy failures: `"Failed to copy
//!   file: <src> -> <dst>"`.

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

	let provider:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

	provider
		.Copy(&PathBuf::from(source), &PathBuf::from(destination), false)
		.await
		.map_err(|e:Common::Enum| {
			format!("Failed to copy file: {} -> {}", source, destination)
		})?;

	dev_log!("vfs-verbose", "copied: {} -> {}", source, destination);

	Ok(Value::Null)
}
