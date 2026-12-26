//! # LibraryMountain::FactTable::Tables::Rest::Constants::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {

	const NAME:&'static str = "Constants";

	type Row = crate::FactTable::Shapes::Constant_Row::Struct;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::Constant_Rows::Const
	}
}
