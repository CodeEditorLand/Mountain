//! # LibraryMountain::FactTable::Tables::Rest::TauriConfig::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {

	const NAME:&'static str = "TauriConfig";

	type Row = crate::FactTable::Shapes::Constant_Row::Struct;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::TauriConfig_Rows::Const
	}
}
