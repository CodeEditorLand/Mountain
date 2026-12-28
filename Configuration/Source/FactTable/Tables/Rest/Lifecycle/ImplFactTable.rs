//! # LibraryMountain::FactTable::Tables::Rest::Lifecycle::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {

	const NAME:&'static str = "Lifecycle";

	type Row = crate::FactTable::Shapes::Lifecycle_Row::Struct;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::Lifecycle_Rows::Const
	}
}
