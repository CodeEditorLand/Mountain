//! # LibraryMountain::FactTable::Tables::Rest::Lifecycle::ImplFactTable: `FactTableContract` for `RestLifecycle`

impl crate::FactTable::Contract::Trait::FactTableContract
	for super::RestLifecycle
{
	const NAME: &'static str = "Lifecycle";

	type Row = crate::FactTable::Shapes::Lifecycle_Row::ShapesLifecycle_Row;

	fn rows() -> &'static [Self::Row] {
		crate::FactTable::Adapters::Lifecycle_Rows::Const
	}
}
