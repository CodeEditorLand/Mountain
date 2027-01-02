//! # LibraryMountain::FactTable::Tables::Generated::Terminals::ImplFactTable: `FactTableContract` for `GeneratedTerminalsRow`

impl crate::FactTable::Contract::Trait::FactTableContract for super::GeneratedTerminalsRow {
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
