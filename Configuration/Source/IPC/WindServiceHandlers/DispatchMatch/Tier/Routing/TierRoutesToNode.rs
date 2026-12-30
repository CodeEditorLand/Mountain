//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierRoutesToNode: whether a subsystem routes to Node

/// Returns whether the capability named by `EnvironmentKey` (`Tier<Name>`)
/// resolves to the `Node` tier through the descriptor-driven resolver.
#[inline]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(EnvironmentKey:&'static str) -> bool {
	let Capability = EnvironmentKey.strip_prefix("Tier").unwrap_or(EnvironmentKey);

	ResolveRouteTier(Capability) == RouteTier::Node
}

use super::{
	ResolveRouteTier::Fn as ResolveRouteTier,
	RouteTier::Enum as RouteTier,
};
