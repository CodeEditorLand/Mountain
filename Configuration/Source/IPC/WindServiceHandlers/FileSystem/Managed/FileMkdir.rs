//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileMkdir
//!
//! ## What this is
//!
//! Legacy wire method `file:mkdir` through the run time's `Writer` trait;
//! recursive by default (`Arguments[1]` honoured when supplied as bool).
//!
//! ## What it refuses
//!
//! - Missing/non-string path or create failures: returned as error strings.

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
		.ok_or("Missing directory path".to_string())?
		.as_str()
		.ok_or("Directory path must be a string".to_string())?;

	let recursive = (Arguments)
		.get(1)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(true);

	let provider:Arc<dyn Writer::Trait> = RunTime.Environment.Require();

	provider.CreateDirectory(&PathBuf::from(path), recursive).await.map_err(
		|e:Common::Enum| format!("Failed to create directory: {}", e),
	)?;

	dev_log!("vfs-verbose", "mkdir: {} (recursive: {})", path, recursive);

	Ok(Value::Null)
}
