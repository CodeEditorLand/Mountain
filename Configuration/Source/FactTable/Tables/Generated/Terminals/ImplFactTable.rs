//! # LibraryMountain::FactTable::Tables::Generated::Terminals::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {
	const NAME:&'static str = "Terminals";

	type Row = (
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static str,
		&'static [&'static str],
		&'static str,
	);

	fn rows() -> &'static [Self::Row] {
		crate::Binary::Shutdown::Exit::TERMINALS
	}
}
