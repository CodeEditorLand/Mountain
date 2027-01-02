//! # LibraryMountain::FactTable::Tables::Generated::Commands::ImplFactTable: `FactTableContract` for `GeneratedCommands`

impl crate::FactTable::Contract::Trait::FactTableContract for super::GeneratedCommands {
	const NAME:&'static str = "Commands";

	type Row = (&'static str, &'static str);

	fn rows() -> &'static [Self::Row] { crate::Command::Registry::ALL }
}
