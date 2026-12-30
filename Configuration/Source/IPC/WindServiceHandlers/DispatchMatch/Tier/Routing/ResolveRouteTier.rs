//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ResolveRouteTier: resolve the routing tier for a subsystem

/// Process env var wins over the compile-time baked value so a single
/// shell export (`export TierStorage=Node`) flips routing without a
/// rebuild. Unrecognised values resolve to Mountain - the safe default
/// is the native Rust path.
pub(super) fn Fn(
	BakedConst:&'static str,

	EnvironmentKey:&'static str,
) -> RouteTier {
	if let Some(Cached) = RouteTiers.read().get(EnvironmentKey) {
		return *Cached;
	}

	let Resolved = Hosted::Environment::Read::String(EnvironmentKey)
		.unwrap_or_else(|| BakedConst.to_string());

	let Tier = match Resolved.as_str() {
		"Node" => RouteTier::Node,

		"NodeDeferred" => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	};

	RouteTiers.write().insert(EnvironmentKey, Tier);

	Tier
}

use super::{RouteTier::Enum as RouteTier, RouteTiers::Const as RouteTiers};
