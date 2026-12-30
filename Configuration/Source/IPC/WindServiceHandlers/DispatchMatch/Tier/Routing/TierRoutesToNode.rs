//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierRoutesToNode: whether a subsystem routes to Node

/// Returns whether the capability named by `EnvironmentKey` (`Tier<Name>`)
/// resolves to the `Node` tier. The default comes from the generated
/// FeatureCore capability row; no hand-authored baseline is passed.
#[inline]
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(EnvironmentKey:&'static str) -> bool {
	ResolveRouteTier(EnvironmentKey) == RouteTier::Node
}

use super::{
	ResolveRouteTier::Fn as ResolveRouteTier,
	RouteTier::Enum as RouteTier,
};
