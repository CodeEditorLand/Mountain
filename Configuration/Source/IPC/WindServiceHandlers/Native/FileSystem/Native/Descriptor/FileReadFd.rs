//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileReadFd: reads a byte range from an open descriptor as a JSON object
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: seeks to `Arguments[1]` and
//!   reads up to `Arguments[2]` bytes from fd `Arguments[0]`, returning
//!   `{buffer: <base64>, bytesRead}`.
//! - `MUST` remove the file from `GetFdTable().Files` for the seek+read and
//!   reinsert it before returning, including on seek/read error (mechanism:
//!   `remove` + unconditional `insert`).
//! - `MUST NOT` read more than 256 MiB: larger `Length` is refused with
//!   `"file:read: length <n> exceeds cap"` (mechanism: `if`/`Result`).
//! - Refuses fd `0` (`"file:read: missing or zero fd"`), unknown fds and
//!   seek/read failures with formatted `Err(String)` (mechanism: `ok_or`/
//!   `map_err`).
//!
//! ## Limits
//!
//! - Returns fewer bytes than requested at end of file (`bytesRead` is the
//!   actual count).
//! - The descriptor is unavailable to concurrent `file:read`/`file:write` calls
//!   while the read runs.

/// Reads a byte range from an open descriptor as a JSON object.
///
/// # Errors
///
/// Returns `Err(String)` when the length exceeds 256 MiB, the fd is zero or
/// unknown, or the seek or read fails.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Fd = ArgU64(&Arguments, 0);

	let Position = ArgU64(&Arguments, 1);

	let Length = ArgU64(&Arguments, 2) as usize;

	if Length > 256 * 1024 * 1024 {
		return Err(format!("file:read: length {} exceeds cap", Length));
	}

	if Fd == 0 {
		return Err("file:read: missing or zero fd".to_string());
	}

	let mut File = GetFdTable()
		.Files
		.remove(&Fd)
		.ok_or_else(|| format!("file:read: unknown fd {}", Fd))?;

	let ReadResult = async {
		File.seek(std::io::SeekFrom::Start(Position)).await.map_err(|E| {
			format!("file:read fd={} seek({}): {}", Fd, Position, E)
		})?;

		let mut Buffer = vec![0u8; Length];

		let mut Total = 0usize;

		while Total < Length {
			let N = File
				.read(&mut Buffer[Total..])
				.await
				.map_err(|E| format!("file:read fd={}: {}", Fd, E))?;

			if N == 0 {
				break;
			}

			Total += N;
		}

		Buffer.truncate(Total);

		Ok::<Vec<u8>, String>(Buffer)
	}
	.await;

	let _ = GetFdTable().Files.insert(Fd, File);

	let Buffer = ReadResult?;

	dev_log!(
		"vfs-verbose",
		"file:read fd={} pos={} len={} read={}",
		Fd,
		Position,
		Length,
		Buffer.len()
	);

	Ok(json!({ "buffer": B64.encode(&Buffer), "bytesRead": Buffer.len() }))
}

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::{
	IPC::WindServiceHandlers::{
		Native::FileSystem::Native::Descriptor::FileOpenFd::Query::GetFdTable::Fn as GetFdTable,
		Shared::Utilities::Wire::JSONValueHelpers::ArgU64::Fn as ArgU64,
	},
	dev_log,
};
