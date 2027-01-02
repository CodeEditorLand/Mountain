//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Product: the product.json object (Element/Sky/Public/product.json)

/// The product.json object (Element/Sky/Public/product.json).
pub fn Fn() -> Option<serde_json::Map<String, Value>> {
	let Compiled =
		include_str!("../../../../../../../../Sky/Public/product.json");

	serde_json::from_str::<Value>(Compiled)
		.ok()
		.and_then(|Value| Value.as_object().cloned())
}

use serde_json::Value;
