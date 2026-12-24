//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::DataTransfer::Data::Record: leaf

/// Records every file-data item carried by `DataTransfer` under `RequestId`.
pub(crate) fn Fn(RequestId:u64, DataTransfer:&Value) {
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

use std::{
	collections::BTreeMap,
	sync::{LazyLock, Mutex},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::super::State::FileDataRegistry::Const as FileDataRegistry;
use super::FileDataOf::Fn as FileDataOf;
