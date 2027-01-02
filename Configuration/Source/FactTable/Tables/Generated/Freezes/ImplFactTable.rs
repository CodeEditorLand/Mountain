//! # LibraryMountain::FactTable::Tables::Generated::Freezes::ImplFactTable: `FactTableContract` for `GeneratedFreezes`

impl crate::FactTable::Contract::Trait::FactTableContract for super::GeneratedFreezes {
	const NAME:&'static str = crate::Surface::Freezes::TABLE;

	type Row = (
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
	);

	fn rows() -> &'static [Self::Row] { crate::Surface::Freezes::ALL }
}
