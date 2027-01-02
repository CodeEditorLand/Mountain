//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::Priorities: closed upstream GraphQL request priority values

/// The closed upstream GraphQL request priority values.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) const Const: &[&str] = &[
	"mutationReconciliation",
	"mutation",
	"interactive",
	"mergeGate",
	"visible",
	"background",
	"enrichment",
];
