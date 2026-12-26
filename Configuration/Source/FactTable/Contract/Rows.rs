//! # LibraryMountain::FactTable::Contract::Rows: table row slice

/// Every row of `Table`, in declared order.
pub fn Fn<Table:crate::FactTable::Contract::Trait::Trait>()

-> &'static [Table::Row] {

	Table::rows()
}
