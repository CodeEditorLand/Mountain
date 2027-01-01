//! # LibraryMountain::IPC::ReactorCoverage::Shape::ExtHost: ext-host-owned namespaces
//!
//! ## Contract
//!
//! - `Tier_Capabilities()` derives the ext-host-owned capabilities from the
//!   generated FeatureCore service-plan policy: a capability is ext-host owned
//!   when its descriptor Host is `ExternalService`/`StockTSNode` or its
//!   `TierDefault` is `Node`, intersected with the Common
//!   `IPC::Channel::Route::Tier` prefix table. No hand capability list exists.
//! - `Namespace(namespace)` MUST be true when a `Route::Tier` row maps
//!   `namespace` to one of `Tier_Capabilities()`.
//!
//! ## Limits
//!
//! - Tier rows whose capability is not ext-host owned stay native (Mountain).
//! - Namespace matching is exact against the Tier row prefix.

/// Tier capabilities served by the extension host, derived from the generated
/// FeatureCore service-plan policy and the Common Route::Tier prefix table.
pub fn Tier_Capabilities() -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Row in crate::Generated_FeatureCore_ServicePlan::Rows() {
		let Ext_Host = Row.Host
			== crate::Generated_FeatureCore_ServicePlan::HOST_EXTERNAL
			|| Row.Host == crate::Generated_FeatureCore_ServicePlan::HOST_STOCK
			|| Row.TierDefault == "Node";

		if !Ext_Host {
			continue;
		}

		let Referenced = Common::IPC::Channel::Route::Tier
			.iter()
			.any(|(_, Capability)| *Capability == Row.Service);

		if Referenced && !Out.contains(&Row.Service) {
			Out.push(Row.Service);
		}
	}

	Out
}

/// Whether a Tier row marks `namespace` as ext-host owned.
pub fn Namespace(namespace: &str) -> bool {
	let Capabilities = Tier_Capabilities();

	Common::IPC::Channel::Route::Tier.iter().any(|&(prefix, capability)| {
		prefix == namespace && Capabilities.contains(&capability)
	})
}
