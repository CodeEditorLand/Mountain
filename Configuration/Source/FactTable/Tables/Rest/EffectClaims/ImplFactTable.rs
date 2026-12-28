//! # LibraryMountain::FactTable::Tables::Rest::EffectClaims::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {

	const NAME:&'static str = "EffectClaims";

	type Row = (&'static str, &'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::Tables::EffectClaims::Rows }
}
