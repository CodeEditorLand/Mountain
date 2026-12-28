//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Product_Configuration::Fn: Product_Configuration

/// The application's product document with the frozen identity overlay.
pub(super) fn Fn() -> Value {

	let Overlay = super::Identity_Overlay::Fn();

	let Product = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::ApplicationRoot::Get::Fn()
		.and_then(|Root| {
			std::fs::read_to_string(
				std::path::Path::new(&Root).join("product.json"),
			)
			.ok()
		})
		.and_then(|Text| serde_json::from_str::<Value>(&Text).ok());

	super::Product_Configuration::Resolve::Resolve(Product, Overlay)
}

pub mod Resolve;

use serde_json::Value;
