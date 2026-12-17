//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileStat
//!
//! ## What this is
//!
//! Legacy wire method `file:stat`: stats a path through the run time's `Reader`
//! trait object; not currently wired (the native variant handles `file:stat`)
//! but preserved for provider-routed callers.
//!
//! ## What it refuses
//!
//! - Missing/non-string path or stat failures: returned as error strings.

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

	let stats = provider
		.StatFile(&PathBuf::from(path))
		.await
		.map_err(|Error| format!("Failed to stat file: {}", Error))?;

	dev_log!("vfs-verbose", "legacy_stat: {}", path);

	Ok(json!(stats))
}
