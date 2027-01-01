//! # LibraryMountain::FactTable::Contract::Walk: table row walker

/// Visits every row of `Table` in declared order.
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>(
	mut Visit: impl FnMut(&'static Table::Row),
) {
	for Row in Table::rows() {
		Visit(Row);
	}
}
