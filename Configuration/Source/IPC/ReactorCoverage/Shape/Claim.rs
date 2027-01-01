//! # LibraryMountain::IPC::ReactorCoverage::Shape::Claim: EffectClaims domain lookup
//!
//! ## Contract
//!
//! - `Domain(command)` MUST return the first EffectClaims domain for the full
//!   command, then its `:` bare segment, then its `.` bare segment, then its
//!   `$`-stripped form, using `crate::EffectClaims::Domain`.
//! - `IsExtHostOwned(command)` MUST be true only when `Domain(command)` is one
//!   of `Ext_Host_Domains()`.
//! - `Ext_Host_Domains()` derives ext-host-owned EffectClaims domains from the
//!   projected SurfaceDescriptor Effect rows (methods mapped through the Common
//!   Route::Tier prefix table) and the FeatureCore service-plan policy in
//!   `Shape::ExtHost::Tier_Capabilities()`; no hand domain list exists.
//!
//! ## Limits
//!
//! - `EffectClaims::Domain` matches `Exact`, `Prefix` and `Suffix` claim rows
//!   only; `Gate` rows do not name a domain here.
//! - A domain claim is evidence, not a guarantee: a delegated request that the
//!   ext-host rejects returns a structured error and is recorded as a gap.

/// EffectClaims domains served by the extension host, derived from the
/// projected SurfaceDescriptor Effect rows whose method prefix maps through
/// `Route::Tier` to an ext-host-owned FeatureCore capability.
pub fn Ext_Host_Domains() -> Vec<&'static str> {
	let Capabilities = super::ExtHost::Tier_Capabilities();

	let mut Out: Vec<&'static str> = Vec::new();

	for &Row in crate::Surface::Projection::EffectClaims::All() {
		let Domain = crate::Surface::Projection::EffectClaims::Domain_Of(Row);

		let (Method, _) =
			crate::Surface::Projection::EffectClaims::Method_Of(Row);

		let Prefix = Method
			.split(|Each: char| Each == ':' || Each == '.')
			.next()
			.unwrap_or("");

		if let Some((_, Capability)) = Common::IPC::Channel::Route::Tier
			.iter()
			.find(|(Name, _)| *Name == Prefix)
		{
			if Capabilities.contains(Capability) && !Out.contains(&Domain) {
				Out.push(Domain);
			}
		}
	}

	Out
}

/// The EffectClaims domain claiming `command`, if any.
pub fn Domain(command: &str) -> Option<&'static str> {
	if let Some(domain) = crate::EffectClaims::Domain(command) {
		return Some(domain);
	}

	if let Some((_, bare)) = command.rsplit_once(':') {
		if let Some(domain) = crate::EffectClaims::Domain(bare) {
			return Some(domain);
		}
	}

	if let Some((_, bare)) = command.rsplit_once('.') {
		if let Some(domain) = crate::EffectClaims::Domain(bare) {
			return Some(domain);
		}
	}

	if let Some(stripped) = command.strip_prefix('$') {
		if let Some(domain) = crate::EffectClaims::Domain(stripped) {
			return Some(domain);
		}
	}

	None
}

/// Whether an ext-host-owned EffectClaims domain claims `command`.
pub fn IsExtHostOwned(command: &str) -> bool {
	match Domain(command) {
		Some(domain) => Ext_Host_Domains().contains(&domain),

		None => false,
	}
}
