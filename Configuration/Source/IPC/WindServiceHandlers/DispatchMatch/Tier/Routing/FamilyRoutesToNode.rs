//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::FamilyRoutesToNode: whether a channel family prefix routes to Node

/// Resolves one IPC channel-family prefix through the single authored
/// `Common::IPC::Channel::Route::Tier` prefix-to-capability mapping and the
/// descriptor-driven `ResolveRouteTier`. Unknown prefixes never route to Node.
#[inline]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Prefix: &str,
) -> bool {
	let Some((_, Capability)) = Common::IPC::Channel::Route::Tier
		.iter()
		.find(|(Name, _)| *Name == Prefix)
	else {
		return false;
	};

	ResolveRouteTier(Capability) == RouteTier::Node
}

use super::{
	ResolveRouteTier::Fn as ResolveRouteTier,
	RouteTier::RoutingRouteTier as RouteTier,
};
