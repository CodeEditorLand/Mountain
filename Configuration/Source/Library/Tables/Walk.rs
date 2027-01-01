//! # LibraryMountain::Tables::Walk: generic fact-table walker wrapper

/// Visits every row of a Rest-fact table generically
/// (`FactTable::Contract::Walk`).
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>(
	Visit: impl FnMut(&'static Table::Row),
) {
	crate::FactTable::Contract::Walk::Fn::<Table>(Visit);
}
