//! # LibraryMountain::Tables::Find: generic fact-table lookup wrapper

/// Returns the first row of a Rest-fact table whose key equals `Key`
/// (`FactTable::Contract::Find`).
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>(
	Key: &str,

	Key_Of: impl Fn(&'static Table::Row) -> &'static str,
) -> Option<&'static Table::Row> {
	crate::FactTable::Contract::Find::Fn::<Table>(Key, Key_Of)
}
