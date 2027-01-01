//! # LibraryMountain::FactTable::Contract::Count: table row count

/// Returns the row count of `Table`.
pub fn Fn<Table: crate::FactTable::Contract::Trait::FactTableContract>() -> usize
{
	Table::rows().len()
}
