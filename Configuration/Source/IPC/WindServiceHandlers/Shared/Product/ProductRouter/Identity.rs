//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::Identity: the one product identity owner
//!
//! ## Contract
//!
//! - `Resolve(Field)`: one product identity field with explicit precedence: the
//!   runtime `Product*` environment override first (dev override), then the
//!   frozen product descriptor row from `Surface::Freezes` matched to the
//!   resolved `ProductFlavor`, then the generated
//!   `Common::Generated::ProductIdentity` / `BuildInfo` constant.
//! - `Frozen(Field)`: the frozen-first precedence used by the product document
//!   overlays (`Product_Configuration`, `ConstructSandboxConfiguration`): the
//!   frozen descriptor row first, then the runtime `Product*` override, then
//!   the generated identity constant, so the product document identity cannot
//!   drift at launch.
//! - `Flavor()`: the resolved product flavor from
//!   `Generated_FeatureCore::Runtime::Flavor::Current` (runtime `ProductFlavor`
//!   override, else the selected profile flavor), cached once.
//! - `Overlay()`: every identity field from
//!   `Common::Generated::ProductIdentity::Identity_Fields` resolved through
//!   `Frozen`, keyed by the product.json field name.
//! - `MUST` derive the field set from the generated identity projection
//!   (`Common::Generated::ProductIdentity::Identity_Fields`), never a local
//!   hand-maintained field list.
//!
//! ## Limits
//!
//! - Reads `Surface::Freezes::ALL` linearly per field; the identity owner is
//!   called a bounded number of times per configuration payload.
//! - Does not validate identity values beyond `Unquote`; consumers validate URI
//!   schemes and non-empty folders where they require it.

/// The resolved product flavor, cached once per process: the runtime
/// `ProductFlavor` override, else the selected profile flavor, else empty.
static Product_Flavor: LazyLock<String> = LazyLock::new(|| {
	crate::Generated_FeatureCore::Runtime::Flavor::Current()
		.filter(|Each| !Each.is_empty())
		.unwrap_or_default()
});

/// The generated identity row for `Field`, when the product document names it.
fn Row(
	Field: &str,
) -> Option<&'static Common::Generated::ProductIdentity::IdentityField> {
	Common::Generated::ProductIdentity::Identity_Fields
		.iter()
		.find(|Each| Each.Key == Field)
}

/// The frozen product descriptor value for `Field`, preferring the row that
/// matches the resolved `ProductFlavor`.
fn Frozen_Row(Field: &str) -> Option<String> {
	let Variant = Product_Flavor.as_str();

	let mut Fallback: Option<&'static str> = None;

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

/// The runtime `Product*` environment override for `Field`, when set.
fn Override(Field: &str) -> Option<String> {
	Hosted::Environment::Read::String(Row(Field)?.Override)
}

/// The generated identity constant for `Field`, when the product document
/// carries the field.
fn Generated(Field: &str) -> Option<String> {
	Row(Field)?.Value.map(str::to_string)
}

/// Resolve one product identity field with the frozen descriptor first: frozen
/// descriptor row, then runtime `Product*` override, then generated constant.
pub fn Frozen(Field: &str) -> Option<String> {
	Frozen_Row(Field).or_else(|| Override(Field)).or_else(|| Generated(Field))
}

/// Resolve one product identity field with the runtime override first: runtime
/// `Product*` override, then frozen descriptor row, then generated constant.
pub fn Resolve(Field: &str) -> Option<String> {
	Override(Field).or_else(|| Frozen_Row(Field)).or_else(|| Generated(Field))
}

/// The resolved product flavor, cached once: runtime `ProductFlavor` override,
/// else the selected profile flavor, else empty.
pub fn Flavor() -> &'static str { Product_Flavor.as_str() }

/// Every product identity field overlaid onto the product document, in
/// generated field order.
pub fn Overlay() -> Map<String, Value> {
	let mut Fields = Map::new();

	for Row in Common::Generated::ProductIdentity::Identity_Fields {
		if let Some(Resolved) = Frozen(Row.Key) {
			Fields.insert(Row.Key.to_string(), Value::String(Resolved));
		}
	}

	Fields
}

use std::sync::LazyLock;

use serde_json::{Map, Value};
