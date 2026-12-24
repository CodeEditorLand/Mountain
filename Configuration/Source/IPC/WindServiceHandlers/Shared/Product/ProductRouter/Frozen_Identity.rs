//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Frozen_Identity::Fn: Frozen_Identity
//!

/// The frozen product identity value for `Field`, preferring the row that
/// matches the `ProductFlavor` environment value.
pub(super) fn Fn(Field:&str) -> Option<String> {
	let Variant = std::env::var("ProductFlavor").unwrap_or_default();

	let mut Fallback:Option<&'static str> = None;

	for (_, Row_Variant, Kind, _, Row_Key, Raw, ..) in
		crate::Surface::Freezes::ALL
	{
		if *Kind != "Product" || *Row_Key != Field {
			continue;
		}

		if !Variant.is_empty() && *Row_Variant == Variant {
			return Some(super::Unquote::Fn(Raw));
		}

		if Fallback.is_none() {
			Fallback = Some(*Raw);
		}
	}

	Fallback.map(super::Unquote::Fn)
}

use serde_json::{Map, Value, json};
