//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Product_Configuration::Fn: Product_Configuration
//!

/// The application's product document with the frozen identity overlay.
pub(super) fn Fn() -> Value {
	let Overlay = super::Identity_Overlay::Fn();

	let Document =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()
			.and_then(|Root| {
				std::fs::read_to_string(
					std::path::Path::new(&Root).join("product.json"),
				)
				.ok()
			})
			.and_then(|Text| serde_json::from_str::<Value>(&Text).ok());

	let mut Fields = match Document {
		Some(Value::Object(mut Fields)) => {
			for (Field, Resolved) in Overlay {
				Fields.insert(Field, Resolved);
			}

			Fields
		},

		_ => Overlay,
	};

	// VS Code reads `extensionEnabledApiProposals` unguarded when matching
	// enabled API proposals; the empty object keeps that read safe when
	// product.json is missing or omits the field.
	Fields
		.entry("extensionEnabledApiProposals".to_string())
		.or_insert_with(|| json!({}));

	Value::Object(Fields)
}

use serde_json::{Map, Value, json};
