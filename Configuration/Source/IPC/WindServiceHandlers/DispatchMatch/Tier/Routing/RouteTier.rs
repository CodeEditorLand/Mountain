//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::RouteTier: resolved routing tier
//!
/// Resolved routing tier for a subsystem prefix (Routing-Schema.md
/// "Tier resolution" table).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Enum {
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
