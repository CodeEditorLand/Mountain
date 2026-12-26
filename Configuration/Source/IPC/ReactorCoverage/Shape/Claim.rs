//! # LibraryMountain::IPC::ReactorCoverage::Shape::Claim: EffectClaims domain lookup
//!
//! ## Contract
//!
//! - `Domain(command)` MUST return the first EffectClaims domain for the full
//!   command, then its `:` bare segment, then its `.` bare segment, then its
//!   `$`-stripped form, using `crate::EffectClaims::Domain`.
//! - `IsExtHostOwned(command)` MUST be true only when `Domain(command)` is one
//!   of `EXT_HOST_DOMAINS`.
//! - `EXT_HOST_DOMAINS` is the explicit semantics table naming EffectClaims
//!   domains served by the extension host (Cocoon).
//!
//! ## Limits
//!
//! - `EffectClaims::Domain` matches `Exact`, `Prefix` and `Suffix` claim rows
//!   only; `Gate` rows do not name a domain here.
//! - A domain claim is evidence, not a guarantee: a delegated request that the
//!   ext-host rejects returns a structured error and is recorded as a gap.

/// EffectClaims domains served by the extension host.
pub const EXT_HOST_DOMAINS:&[&str] = &[
	"Authentication",

	"Debug",

	"Git",

	"LanguageFeatures",

	"Languages",

	"SCM",

	"Task",
];

/// The EffectClaims domain claiming `command`, if any.
pub fn Domain(command:&str) -> Option<&'static str> {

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
pub fn IsExtHostOwned(command:&str) -> bool {

	match Domain(command) {
		Some(domain) => EXT_HOST_DOMAINS.contains(&domain),

		None => false,
	}
}
