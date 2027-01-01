//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ResolveRouteTier: resolve the routing tier for a subsystem

/// Resolves through the descriptor policy: the generated FeatureCore
/// service-plan descriptor row names the capability's `TierGate` and default
/// tier, and `Generated_FeatureCore::Runtime::Capability::Resolve` applies the
/// runtime `Tier<Name>` override, then the selected profile snapshot, then the
/// registry default. Only a `TierGate::Routed` capability honours a
/// `Node`/`NodeDeferred` override; `PinnedNative`, `External` and `Unrouted`
/// capabilities always resolve to Mountain (no Cocoon forward). Unrecognised
/// values resolve to Mountain - the safe default is the native Rust path.
pub(super) fn Fn(Capability: &'static str) -> RouteTier {
	if let Some(Cached) = RouteTiers.read().get(Capability) {
		return *Cached;
	}

	let Descriptor = crate::Generated_FeatureCore_ServicePlan::Find(Capability);

	let Gate = Descriptor.map(|Row| Row.TierGate).unwrap_or("unrouted");

	let Resolved =
		crate::Generated_FeatureCore::Runtime::Capability::Resolve(Capability)
			.unwrap_or_else(|| {
				Descriptor
					.map(|Row| Row.TierDefault.to_string())
					.unwrap_or_else(|| "Mountain".to_string())
			});

	let Tier = match (Gate, Resolved.as_str()) {
		("routed", "Node") => RouteTier::Node,

		("routed", "NodeDeferred") => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	};

	RouteTiers.write().insert(Capability, Tier);

	Tier
}

use super::{
	RouteTier::RoutingRouteTier as RouteTier,
	RouteTiers::Const as RouteTiers,
};
