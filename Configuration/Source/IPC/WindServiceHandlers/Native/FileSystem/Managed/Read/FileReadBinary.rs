//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Read::FileReadBinary: reads `Arguments[0]` through the run time's `Reader` as base64
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: reads `Arguments[0]`
//!   via `Reader::ReadFile` and returns the bytes as `{ buffer: <base64> }` for
//!   `VSBuffer.wrap()`.
//! - `MUST NOT` decode content as UTF-8: `Vec<u8>` is base64-encoded
//!   (mechanism: `B64.encode`).
//! - Refuses a missing or non-string path and read failures with `"Failed to
//!   read binary file: <error>"` (mechanism: `M!` `Context` + `?`).
//!
//! ## Limits
//!
//! - Active in `DispatchMatch` for `file:readBinary`.
//! - Content normalization belongs to the provider; this handler only returns
//!   the bytes.

/// Reads `Arguments[0]` through the run time's `Reader` as base64.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or not a JSON
/// string, or when `Reader::ReadFile` fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let provider: Arc<dyn Reader::ContractReader> =
		RunTime.Environment.Require();

	let content = M!(provider
		.ReadFile(&PathBuf::from(path))
		.await
		|> Context("Failed to read binary file"))?;

	dev_log!("vfs-verbose", "readBinary: {} ({} bytes)", path, content.len());

	Ok(json!({ "buffer": B64.encode(&content) }))
}

use std::{path::PathBuf, sync::Arc};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{
	Environment::Requires::EnvironmentRequires as _,
	FileSystem::Reader,
};
use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
