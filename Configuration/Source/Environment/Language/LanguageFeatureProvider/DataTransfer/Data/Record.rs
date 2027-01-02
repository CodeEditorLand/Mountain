//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Record: records every file-data item carried by `DataTransfer` under `RequestID`

/// Records every file-data item carried by `DataTransfer` under `RequestID`.
pub(crate) fn Fn(RequestID: u64, DataTransfer: &Value) {
	let Some(Items) = DataTransfer.get("items").and_then(Value::as_array)
	else {
		return;
	};

	let mut Registry =
		FileDataRegistry.lock().unwrap_or_else(Hosted::Poison::Recover::Fn);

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

		if let Some((DataID, Bytes)) = FileDataOf(Item) {
			Registry.insert((RequestID, DataID), Bytes);
		}
	}
}

use std::sync::{LazyLock, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::{
	super::State::FileDataRegistry::Const as FileDataRegistry,
	FileDataOf::Fn as FileDataOf,
};
