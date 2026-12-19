//! # Mountain::IPC::WindServiceHandlers::FileSystem::Managed::FileReadBinary
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: reads `Arguments[0]`
//!   via `Reader::ReadFile` and returns the bytes as a JSON number array for
//!   `VSBuffer.wrap()`.
//! - `MUST NOT` decode or transform content: `Vec<u8>` is serialized directly
//!   (mechanism: `json!(content)`).
//! - Refuses a missing or non-string path and read failures with `"Failed to
//!   read binary file: <error>"` (mechanism: `M!` `Context` + `?`).
//!
//! ## Limits
//!
//! - Active in `DispatchMatch` for `file:readBinary`.
//! - Content normalization belongs to the provider; this handler only returns
//!   the bytes.

use std::{path::PathBuf, sync::Arc};

use Common::{Environment::Requires::Trait as _, FileSystem::Reader};
use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Reads `Arguments[0]` through the run time's `Reader` as a byte array.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Reader::ReadFile` fails.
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

	let content = M!(provider
		.ReadFile(&PathBuf::from(path))
		.await
		|> Context("Failed to read binary file"))?;

	dev_log!("vfs-verbose", "readBinary: {} ({} bytes)", path, content.len());

	Ok(json!(content))
}
