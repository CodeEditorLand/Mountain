//! # LibraryMountain::FactTable::Tables::Rest::AgentDirectories::ImplFactTable: `FactTableContract` for `RestAgentDirectories`

impl crate::FactTable::Contract::Trait::FactTableContract
	for super::RestAgentDirectories
{
	const NAME: &'static str = "AgentDirectories";

	type Row = crate::Tables::AgentDirectories::Row;

	fn rows() -> &'static [Self::Row] { crate::Tables::AgentDirectories::Rows }
}
