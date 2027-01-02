//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write::FileWriteBinary: writes `Arguments[1]` to `Arguments[0]` through the run time's `Writer`
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: writes the bytes of
//!   `Arguments[1]` to `Arguments[0]` via `Writer::WriteFile(path, bytes, true,
//!   true)` and returns `null`.
//! - `MUST` create and overwrite: both flags are `true` (mechanism:
//!   `Writer::WriteFile` arguments).
//! - `MUST` accept the same content shapes as `file:write` through
//!   `Utilities::Wire::BufferBytes`: a UTF-8 string, a byte-number array, `{
//!   buffer: [u8...] }` or `{ buffer: "<base64>" }`.
//! - Refuses a missing or non-string path, an undecodable content value and
//!   write failures with `"Failed to write binary file: <error>"` (mechanism:
//!   `ok_or`/`map_err` on `Result`).
//!
//! ## Limits
//!
//! - Active in `DispatchMatch` for `file:writeBinary`.
//! - Does not validate that byte-number array entries are in `0..=255`;
//!   `BufferBytes` truncates each entry to its low byte and drops non-unsigned
//!   entries.

/// Writes `Arguments[1]` to `Arguments[0]` through the run time's `Writer`.
///
/// # Errors
///
/// Returns `Err(String)` when a path or content argument is missing, the
/// content value cannot be decoded into bytes, or `Writer::WriteFile` fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let path = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	let content_bytes = M!((decode_content(
		Arguments.get(1).ok_or("Missing file content".to_string())?,
	)) |> Context("Failed to write binary file"))?;

	let content_len = content_bytes.len();

	{
		let Eliminated: Arc<dyn Writer::ContractWriter> =
			RunTime.Environment.Require();

		Eliminated
	}
	.WriteFile(&PathBuf::from(path), content_bytes, true, true)
	.await
	.map_err(|e: Error_Common::ErrorCommon| {
		format!("Failed to write binary file: {}", e)
	})?;

	dev_log!("vfs-verbose", "writeBinary: {} ({} bytes)", path, content_len);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileWriteBinary",
		),
	)
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	FileSystem::Writer,
};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::BufferBytes::Fn as decode_content,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
