//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileRead
//!
//! ## What this is
//!
//! Legacy wire method `file:read` (UTF-8 content) through the run time's
//! `FileSystemReader` trait; not currently wired (the native variant handles
//! `file:read`) but kept for future per-provider routing.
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
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let provider:Arc<dyn Reader::Trait> = RunTime.Environment.Require();

	let content = provider
		.ReadFile(&PathBuf::from(path))
		.await
		.map_err(|Error| format!("Failed to read file: {}", Error))?;

	dev_log!("vfs-verbose", "read: {} ({} bytes)", path, content.len());

	Ok(json!(content))
}
