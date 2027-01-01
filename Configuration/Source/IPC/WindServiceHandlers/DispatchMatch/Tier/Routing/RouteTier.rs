//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::RouteTier: resolved routing tier
/// Resolved routing tier for a capability family, derived from the generated
/// FeatureCore service-plan descriptor (`TierGate`) and the selected profile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RoutingRouteTier {

	/// Mountain-native Rust handlers (the default for most prefixes).
	Mountain,

	/// Every call in the family forwards to Cocoon (Node) - the
	/// Mountain-native arms below never match.
	Node,

	/// Mountain arms serve the commands they implement; family members
	/// with no Mountain arm defer to Cocoon via the unknown-command
	/// catch-all (same machinery as `TierIPC=NodeDeferred`).
	NodeDeferred,
}
