//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierRoutesToNode: whether a subsystem routes to Node

/// Returns whether the subsystem resolves to the `Node` tier.
#[inline]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	BakedConst:&'static str,

	EnvironmentKey:&'static str,
) -> bool {

	ResolveRouteTier(BakedConst, EnvironmentKey) == RouteTier::Node
}

use super::{
	ResolveRouteTier::Fn as ResolveRouteTier,
	RouteTier::Enum as RouteTier,
};
