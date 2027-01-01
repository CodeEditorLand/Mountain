//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::RouteTiers: resolved tiers cached per environment key

/// Resolved tiers, cached per environment key for the process lifetime.
/// The environment is read once per key on first use: the match guards
/// below run on every request, and `std::env::var` allocates a string and
/// takes the process environment lock.
pub(super) static Const: std::sync::LazyLock<
	parking_lot::RwLock<bbtree::unsync::BBTreeMap<&'static str, RouteTier>>,
> = std::sync::LazyLock::new(|| {
	parking_lot::RwLock::new(bbtree::unsync::BBTreeMap::new())
});

use super::RouteTier::RoutingRouteTier as RouteTier;
