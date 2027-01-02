//! # LibraryMountain::FactTable::Tables::Rest::TauriConfig::ImplFactTable: `FactTableContract` for `TauriConfiguration`

impl crate::FactTable::Contract::Trait::FactTableContract
	for super::TauriConfiguration
{
	const NAME: &'static str = "TauriConfig";

	type Row = crate::FactTable::Shapes::Constant_Row::ShapesConstant_Row;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::TauriConfig_Rows::Const
	}
}
