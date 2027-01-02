//! # LibraryMountain::FactTable::Tables::Generated::Environment::ImplFactTable: `FactTableContract` for `GeneratedEnvironment`

impl crate::FactTable::Contract::Trait::FactTableContract for super::GeneratedEnvironment {
	const NAME:&'static str = "Environment";

	type Row = (&'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::LandFixTier::ALL }
}
