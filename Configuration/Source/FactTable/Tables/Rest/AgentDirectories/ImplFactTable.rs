//! # LibraryMountain::FactTable::Tables::Rest::AgentDirectories::ImplFactTable

impl crate::FactTable::Contract::Trait::Trait for super::Struct {

	const NAME:&'static str = "AgentDirectories";

	type Row = crate::Tables::AgentDirectories::Row;

	fn rows() -> &'static [Self::Row] { crate::Tables::AgentDirectories::Rows }
}
