//! # LibraryMountain::FactTable::Contract::Contains: table key membership

/// Whether `Table` has a row whose key equals `Key`.
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>(
	Key: &str,

	Key_Of: impl Fn(&'static Table::Row) -> &'static str,
) -> bool {
	super::Find::Fn::<Table>(Key, Key_Of).is_some()
}
