//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileWriteFd::Fn::Fn: writes a byte range to an open descriptor

/// Writes a byte slice to an open descriptor at a position.
///
/// # Errors
///
/// Returns `Err(String)` when the data argument cannot be decoded, the fd is
/// zero or unknown, or the seek, write or flush fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Fd = ArgU64(&Arguments, 0);

	let Position = ArgU64(&Arguments, 1);

	let Bytes = M!(Arguments
		|> Key(2)
		|> Map(ExtractBytes)
		|> Default)
	.ok_or_else(|| {
		format!("file:write fd={}: data argument carries no bytes", Fd)
	})?;

	let Offset = ArgU64(&Arguments, 3) as usize;

	let Length = ArgU64(&Arguments, 4) as usize;

	if Fd == 0 {
		return Err("file:write: missing or zero fd".to_string());
	}

	let End = Offset.saturating_add(Length).min(Bytes.len());

	let Slice = Bytes.get(Offset..End).unwrap_or(&[]);

	let mut File = GetFdTable()
		.Files
		.remove(&Fd)
		.ok_or_else(|| format!("file:write: unknown fd {}", Fd))?;

	let WriteResult = async {
		File.seek(std::io::SeekFrom::Start(Position)).await.map_err(|E| {
			format!("file:write fd={} seek({}): {}", Fd, Position, E)
		})?;

		File.write_all(Slice)
			.await
			.map_err(|E| format!("file:write fd={}: {}", Fd, E))?;

		File.flush()
			.await
			.map_err(|E| format!("file:write fd={} flush: {}", Fd, E))?;

		Ok::<usize, String>(Slice.len())
	}
	.await;

	let _ = GetFdTable().Files.insert(Fd, File);

	let Written = WriteResult?;

	dev_log!(
		"vfs-verbose",

		"file:write fd={} pos={} wrote={}",

		Fd,

		Position,

		Written
	);

	Ok(json!(Written))
}

use serde_json::{Value, json};

use tokio::io::{AsyncSeekExt, AsyncWriteExt};

use super::ExtractBytes::Fn as ExtractBytes;

use crate::{
	IPC::WindServiceHandlers::{
		Native::FileSystem::Native::Descriptor::FileOpenFd::Query::GetFdTable::Fn as GetFdTable,
		Shared::Utilities::Wire::JSONValueHelpers::ArgU64::Fn as ArgU64,
	},
	dev_log,
};
