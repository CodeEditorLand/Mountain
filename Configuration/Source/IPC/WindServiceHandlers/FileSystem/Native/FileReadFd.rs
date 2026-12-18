//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileReadFd
//!
//! ## What this is
//!
//! Wire method `file:read` (fd form): positional read from a descriptor opened
//! via `file:open`, taking `[fd, pos, length]` and returning
//! `{buffer: [u8...], bytesRead}`; the file is taken out of `FD_TABLE` for the
//! seek+read and reinserted afterwards (also on error).
//!
//! ## What it refuses
//!
//! - Fd `0`: `"file:read: missing or zero fd"`; unknown fd, seek/read failures:
//!   formatted error strings.

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::{
	IPC::WindServiceHandlers::{
		FileSystem::Native::FileOpenFd::GetFdTable,
		Utilities::JSONValueHelpers::ArgU64,
	},
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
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

	Ok(json!({ "buffer": Buffer, "bytesRead": Buffer.len() }))
}
