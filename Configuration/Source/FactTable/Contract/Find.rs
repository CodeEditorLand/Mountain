//! # LibraryMountain::FactTable::Contract::Find: table key lookup

/// Returns the first row of `Table` whose key equals `Key`.
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>(
	Key: &str,

	Key_Of: impl Fn(&'static Table::Row) -> &'static str,
) -> Option<&'static Table::Row> {
	for Row in Table::rows() {
		if Key_Of(Row) == Key {
			return Some(Row);
		}
	}

	None
}
