//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Read::FileStat
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: stats `Arguments[0]`
//!   via `Reader::StatFile` and returns the `Stat::Struct` as JSON.
//! - Refuses a missing or non-string path and stat failures with `"Failed to
//!   stat file: <error>"` (mechanism: `M!` `Context` + `?`).
//!
//! ## Limits
//!
//! - Not routed by `DispatchMatch` today; the native `file:stat` handler serves
//!   that wire name.
//! - Returns `Stat::Struct`'s serde shape, not VS Code `IStat`.

/// Stats `Arguments[0]` through the run time's `Reader`.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Reader::StatFile` fails.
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

	dev_log!("vfs-verbose", "legacy_stat: {}", path);

	Ok(json!(M!(provider
		.StatFile(&PathBuf::from(path))
		.await
		|> Context("Failed to stat file"))?))
}

use std::{path::PathBuf, sync::Arc};

use Common::{Environment::Requires::Trait as _, FileSystem::Reader};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
