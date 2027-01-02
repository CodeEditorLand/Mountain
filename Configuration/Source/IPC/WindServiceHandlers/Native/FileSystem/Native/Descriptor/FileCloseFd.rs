//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileCloseFd: removes an open descriptor from the shared fd table
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: removes fd `Arguments[0]` from
//!   `GetFdTable().Files` and returns `null`.
//! - `MUST NOT` fail on a missing, zero or unknown fd: returns `Ok(null)`
//!   (mechanism: early return for `Fd == 0`; `remove` result is logged).
//!
//! ## Limits
//!
//! - Never returns `Err`.
//! - Closing means dropping the stored `File`; no explicit close call or flush
//!   is performed.

/// Removes an open descriptor from the shared fd table.
///
/// # Errors
///
/// Never returns `Err`; missing, zero or unknown fds are ignored.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Fd =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(0);

	if Fd == 0 {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"FileSystem:FileCloseFd",
			),
		);
	}

	let Removed = GetFdTable().Files.remove(&Fd).is_some();

	dev_log!("vfs", "file:close fd={} removed={}", Fd, Removed);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileCloseFd",
		),
	)
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Query::GetFdTable::Fn as GetFdTable,
	dev_log,
};
