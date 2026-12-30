//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ResolveRouteTier: resolve the routing tier for a subsystem

/// Resolves through the generated FeatureCore capability query: a runtime
/// `Tier<Name>` environment override wins over the selected profile's resolved
/// capability value, which wins over the registry default, so a single shell
/// export (`export TierStorage=Node`) flips routing without a rebuild and a
/// profile overlay decides the packaged default. Unrecognised values resolve
/// to Mountain - the safe default is the native Rust path.
pub(super) fn Fn(EnvironmentKey:&'static str) -> RouteTier {
	if let Some(Cached) = RouteTiers.read().get(EnvironmentKey) {
		return *Cached;
	}

	let Capability = EnvironmentKey.strip_prefix("Tier").unwrap_or(EnvironmentKey);

	let Resolved = crate::Generated_FeatureCore::Runtime::Capability::Resolve(Capability)
		.unwrap_or_else(|| "Mountain".to_string());

	let Tier = match Resolved.as_str() {
		"Node" => RouteTier::Node,

		"NodeDeferred" => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	};

	RouteTiers.write().insert(EnvironmentKey, Tier);

	Tier
}

use super::{RouteTier::Enum as RouteTier, RouteTiers::Const as RouteTiers};
