//! # LibraryMountain::FactTable::Tables::Rest::Constants::ImplFactTable: `FactTableContract` for `RestConstants`

impl crate::FactTable::Contract::Trait::FactTableContract
	for super::RestConstants
{
	const NAME: &'static str = "Constants";

	type Row = crate::FactTable::Shapes::Constant_Row::ShapesConstant_Row;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::Constant_Rows::Const
	}
}
