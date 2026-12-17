//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileExists
//!
//! ## What this is
//!
//! Legacy wire method `file:exists`: boolean via a `StatFile` probe on the
//! run time's `Reader` trait object.
//!
//! ## What it refuses
//!
//! - Missing or non-string path: returned as error strings; probe errors are
//!   treated as `false`.

use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{Environment::Requires::Trait as _, FileSystem::Reader};
use serde_json::{Value, json};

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

	let provider:Arc<dyn Reader::Trait> = RunTime.Environment.Require();

	let exists = provider.StatFile(&PathBuf::from(path)).await.is_ok();

	dev_log!("vfs-verbose", "exists: {} = {}", path, exists);

	Ok(json!(exists))
}
