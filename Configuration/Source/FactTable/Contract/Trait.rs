//! # LibraryMountain::FactTable::Contract::Trait: a Rest-derived fact table

/// A Rest-derived fact table with a stable name and a row slice.
pub trait FactTableContract {

	/// Stable table name.
	const NAME:&'static str;

	/// One row in the table.
	type Row: 'static;

	/// Every row in the table, in declared order.
	fn rows() -> &'static [Self::Row];
}
