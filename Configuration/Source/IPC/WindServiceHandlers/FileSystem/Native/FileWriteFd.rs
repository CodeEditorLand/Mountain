//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native::FileWriteFd
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: writes a byte range of
//!   `Arguments[2]` at offset `Arguments[1]` to fd `Arguments[0]`, using
//!   `Arguments[3]` as the data offset and `Arguments[4]` as the length, then
//!   flushes and returns the bytes written.
//! - `MUST` accept a bare number array, `{buffer}`/`{data}` wrappers
//!   (recursively), or a stringified index map as the data argument (mechanism:
//!   `ExtractBytes`).
//! - `MUST` remove the file from `GetFdTable().Files` for the write and
//!   reinsert it before returning, including on seek/write/flush error
//!   (mechanism: `remove` + unconditional `insert`).
//! - Refuses a data argument `ExtractBytes` cannot decode, fd `0`, unknown fds
//!   and seek/write/flush failures with formatted `Err(String)` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - No length cap: the slice is bounded by the extracted byte vector.
//! - Writes beyond the extracted data are clipped to its length.
//!
//! Implementation detail: `ExtractBytes` is used only by `Fn`.
//! Test harness: `Test` holds the unit cases for `ExtractBytes`.

use serde_json::{Value, json};

use tokio::io::{AsyncSeekExt, AsyncWriteExt};

use crate::{
	IPC::WindServiceHandlers::{
		FileSystem::Native::FileOpenFd::GetFdTable,
		Utilities::JSONValueHelpers::ArgU64,
	},
	dev_log,
};

/// Recovers raw bytes from any of the JSON shapes a VSBuffer takes on the
/// wire. Returns `None` when the value is not one of those shapes or an index
/// map is malformed.
fn ExtractBytes(Data:&Value) -> Option<Vec<u8>> {

	match Data.as_array() {
		Some(Array) => {
			return Some(
				Array
					.iter()
					.filter_map(Value::as_u64)
					.map(|B| B as u8)
					.collect(),
			);
		},

		None => {},
	}

	match Data.as_object() {
		Some(Object) => {
			match M!(Object |> Key("buffer")) {
				Some(Inner) => {
					return ExtractBytes(Inner);
				},

				None => {},
			}

			match M!(Object |> Key("data")) {
				Some(Inner) => {
					return ExtractBytes(Inner);
				},

				None => {},
			}

			// Uint8Array stringified as an index map: keys "0".."N-1".
			if !Object.is_empty()

				&& Object.keys().all(|K| K.bytes().all(|B| B.is_ascii_digit()))

			{
				let mut Bytes = vec![0u8; Object.len()];

				for (Key, Val) in Object {
					let Index:usize = Key.parse().ok()?;

					if Index >= Bytes.len() {
						return None;
					}

					Bytes[Index] = Val.as_u64()? as u8;
				}

				return Some(Bytes);
			}
		},

		None => {},
	}

	None
}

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

/// Proves `ExtractBytes` accepts bare arrays, `buffer` wrappers and index
/// maps, and refuses empty or out-of-range maps.
#[cfg(test)]
mod Test {
	use super::*;

	/// A bare number array yields its bytes.
	#[test]
	fn test_bare_array() {
		assert_eq!(ExtractBytes(&json!([104, 105])), Some(vec![104, 105]));
	}

	/// A `{buffer}` wrapper yields the wrapped bytes.
	#[test]
	fn test_buffer_wrapper() {
		assert_eq!(
			ExtractBytes(&json!({ "buffer": [104, 105] })),

			Some(vec![104, 105])
		);
	}

	/// Nested `{buffer}` wrappers unwrap recursively.
	#[test]
	fn test_nested_buffer_wrapper() {
		assert_eq!(
			ExtractBytes(&json!({ "buffer": { "buffer": [104, 105] } })),

			Some(vec![104, 105])
		);
	}

	/// A stringified index map yields bytes in index order.
	#[test]
	fn test_index_map() {
		assert_eq!(
			ExtractBytes(&json!({ "0": 104, "1": 105 })),

			Some(vec![104, 105])
		);
	}

	/// An index map with an index past its length is refused.
	#[test]
	fn test_index_map_out_of_range_returns_none() {
		assert_eq!(ExtractBytes(&json!({ "0": 104, "5": 105 })), None);
	}

	/// An empty object carries no payload and is refused.
	#[test]
	fn test_empty_object_returns_none() {
		assert_eq!(ExtractBytes(&json!({})), None);
	}
}
