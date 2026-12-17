//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileReaddir
//!
//! ## What this is
//!
//! Legacy wire method `file:readdir` returning raw entries from the run time's
//! `FileSystemReader`; not currently wired (the native variant serves
//! `file:readdir`).
//!
//! ## What it refuses
//!
//! - Missing/non-string path or read failures: returned as error strings.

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
		.ok_or("Missing directory path".to_string())?
		.as_str()
		.ok_or("Directory path must be a string".to_string())?;

	let provider:Arc<dyn Reader::Trait> = RunTime.Environment.Require();

	let entries = provider
		.ReadDirectory(&PathBuf::from(path))
		.await
		.map_err(|Error| format!("Failed to read directory: {}", Error))?;

	dev_log!(
		"vfs-verbose",
		"readdir_legacy: {} ({} entries)",
		path,
		entries.len()
	);

	Ok(json!(entries))
}
