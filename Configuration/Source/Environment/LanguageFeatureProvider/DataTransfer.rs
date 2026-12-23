//! # LibraryMountain::Environment::LanguageFeatureProvider::DataTransfer: paste/drop file data cache
//!
//! ## Contract
//!
//! - `Record(<requestId>, <dataTransfer>)`: walks the extHost `DataTransferDTO`
//!   (`{ items: [[mime, item], ...] }`), reads each item's `fileData`
//!   descriptor (`id`, `name`, `uri`, `data`/`bytes`) and stores the decoded
//!   bytes under `(requestId, dataId)`. `data` accepts a base64 string, a byte
//!   array or an object `{ buffer }`/`{ data }`; an item without readable bytes
//!   is skipped.
//! - `Resolve(<requestId>, <dataId>) -> Option<Vec<u8>>`: returns the bytes
//!   recorded for the request/data pair, or `None` when the request has
//!   completed, the item carried no bytes, or the id is unknown.
//! - `Release(<requestId>)`: removes every entry recorded for the request.
//! - `Hold(<requestId>) -> RequestGuard`: returns a drop guard that calls
//!   `Release` when it leaves scope, so a cancelled or dropped provider forward
//!   still removes its cached file data.
//! - `MUST` keep the entry alive only while the provider forward is in flight:
//!   `ProvidePasteEdits`/`ProvideDocumentOnDropEdits` record before the
//!   `$provide*` request and release after it settles, mirroring the upstream
//!   `DataTransferFileCache` lifetime (the extension resolves file data while
//!   its provider callback runs).
//! - `MUST` never hold the registry lock across an await: every function is
//!   synchronous and returns owned values.
//!
//! ## Limits
//!
//! - Process-local only: the cache is a `LazyLock<Mutex<...>>` static and is
//!   lost on restart; an abandoned request (for example a cancelled forward
//!   whose release path is skipped) leaves its entries until the process exits
//!   or a later request reuses the same numeric request id.
//! - Stores only file bytes; string/URI-list items and the
//!   `prepareDocumentPaste` data transfer are not cached because the extHost
//!   throws `NotImplementedError` for file resolution during prepare.
//! - Does not validate that the `dataId` belongs to the request's provider
//!   handle: the request id is the isolation key, as in upstream
//!   `DataTransferFileCache`.

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

/// One cached file-data entry keyed by `(requestId, dataId)`.
type FileKey = (u64, String);

/// The process-local paste/drop file-data cache.
static FileDataRegistry:LazyLock<Mutex<BTreeMap<FileKey, Vec<u8>>>> =
	LazyLock::new(|| Mutex::new(BTreeMap::new()));

/// Decodes a `data`/`bytes` field into raw bytes.
fn BytesOf(Value:&Value) -> Option<Vec<u8>> {
	match Value {
		Value::String(Text) => Some(STANDARD.decode(Text).ok()?),

		Value::Array(Items) => {
			let mut Bytes = Vec::with_capacity(Items.len());

			for Item in Items {
				let Byte = Item.as_u64()?;

				Bytes.push(u8::try_from(Byte).ok()?);
			}

			Some(Bytes)
		},

		Value::Object(Object) => {
			Object
				.get("buffer")
				.or_else(|| Object.get("data"))
				.or_else(|| Object.get("bytes"))
				.and_then(BytesOf)
		},

		_ => None,
	}
}

/// Reads the file descriptor of one data-transfer item.
fn FileDataOf(Item:&Value) -> Option<(String, Vec<u8>)> {
	let File = Item.get("fileData")?;

	let Object = File.as_object()?;

	let Id = Object
		.get("id")
		.or_else(|| Object.get("dataId"))
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())?
		.to_string();

	let Bytes = Object
		.get("data")
		.or_else(|| Object.get("bytes"))
		.or_else(|| Object.get("buffer"))
		.and_then(BytesOf)?;

	Some((Id, Bytes))
}

/// Records every file-data item carried by `DataTransfer` under `RequestId`.
pub(crate) fn Record(RequestId:u64, DataTransfer:&Value) {
	let Some(Items) = DataTransfer.get("items").and_then(Value::as_array)
	else {
		return;
	};

	let mut Registry = FileDataRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	for Entry in Items {
		// ExtHost `DataTransferDTO.items` is `[[mime, item], ...]`; accept a
		// bare item object too so a flattened producer still resolves.
		let Item = match Entry {
			Value::Array(Pair) => {
				match Pair.get(1) {
					Some(Item) => Item,

					None => continue,
				}
			},

			Value::Object(_) => Entry,

			_ => continue,
		};

		if let Some((DataId, Bytes)) = FileDataOf(Item) {
			Registry.insert((RequestId, DataId), Bytes);
		}
	}
}

/// Returns the bytes recorded for `(RequestId, DataId)`.
pub(crate) fn Resolve(RequestId:u64, DataId:&str) -> Option<Vec<u8>> {
	let Registry = FileDataRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.get(&(RequestId, DataId.to_string())).cloned()
}

/// Removes every entry recorded for `RequestId`.
pub(crate) fn Release(RequestId:u64) {
	let mut Registry = FileDataRegistry
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Registry.retain(|(EntryRequestId, _), _| *EntryRequestId != RequestId);
}

/// Drop guard that releases one request's cached file data.
pub(crate) struct RequestGuard {
	/// Request id whose entries are released on drop.
	RequestId:u64,
}

impl Drop for RequestGuard {
	fn drop(&mut self) { Release(self.RequestId); }
}

/// Returns a guard that releases `RequestId`'s cached file data on drop.
pub(crate) fn Hold(RequestId:u64) -> RequestGuard { RequestGuard { RequestId } }
