//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ResolveRouteTier: resolve the routing tier for a subsystem

/// Runtime environment wins over the baked build-profile snapshot, which wins
/// over the generated FeatureCore capability default, so a single shell export
/// (`export TierStorage=Node`) flips routing without a rebuild and a profile
/// overlay decides the packaged default. Unrecognised values resolve to
/// Mountain - the safe default is the native Rust path.
pub(super) fn Fn(EnvironmentKey:&'static str) -> RouteTier {
	if let Some(Cached) = RouteTiers.read().get(EnvironmentKey) {
		return *Cached;
	}

	let Capability = EnvironmentKey.strip_prefix("Tier").unwrap_or(EnvironmentKey);

	let Fallback = crate::Generated_FeatureCore::Runtime::Capability::Default(Capability)
		.unwrap_or("Mountain");

	let Resolved = Hosted::Environment::Read::String(EnvironmentKey)
		.or_else(|| crate::LandFixTier::Baked.Resolve(EnvironmentKey))
		.unwrap_or_else(|| Fallback.to_string());

	let Tier = match Resolved.as_str() {
		"Node" => RouteTier::Node,

		"NodeDeferred" => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	};

	RouteTiers.write().insert(EnvironmentKey, Tier);

	Tier
}

use super::{RouteTier::Enum as RouteTier, RouteTiers::Const as RouteTiers};
