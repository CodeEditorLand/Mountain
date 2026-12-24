//! # LibraryMountain::FactTable::Tables::Generated::Environment::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {
	const NAME:&'static str = "Environment";

	type Row = (&'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::LandFixTier::ALL }
}
