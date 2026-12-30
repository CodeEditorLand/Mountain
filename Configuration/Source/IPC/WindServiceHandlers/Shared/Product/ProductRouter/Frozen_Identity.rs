//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Frozen_Identity::Fn: Frozen_Identity

/// The build profile's product flavor, resolved once: a runtime `ProductFlavor`
/// override wins, else the resolved profile/overlay value baked into the
/// generated Environment table, else empty. `Identity_Overlay` resolves a
/// dozen identity fields per product-configuration request, so a per-field
/// read and allocation is pure waste.
static Product_Flavor:LazyLock<String> = LazyLock::new(|| {
	crate::LandFixTier::Baked.Resolve("ProductFlavor")
		.filter(|Each| !Each.is_empty())
		.unwrap_or_default()
});

/// The frozen product identity value for `Field`, preferring the row that
/// matches the `ProductFlavor` environment value.
pub(super) fn Fn(Field:&str) -> Option<String> {
	let Variant = Product_Flavor.as_str();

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

use std::sync::LazyLock;

use serde_json::{Map, Value, json};
