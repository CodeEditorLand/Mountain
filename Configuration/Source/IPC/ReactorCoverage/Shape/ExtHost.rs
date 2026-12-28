//! # LibraryMountain::IPC::ReactorCoverage::Shape::ExtHost: ext-host-owned namespaces
//!
//! ## Contract
//!
//! - `TIER_CAPABILITIES` is the explicit semantics table naming the
//!   `Common::IPC::Channel::Route::Tier` capabilities whose IPC families are
//!   served by the extension host (Cocoon): `Auth`, `Debug`, `SCM`,
//!   `LanguageFeatures` and `Tasks`.
//! - `Namespace(namespace)` MUST be true when a `Route::Tier` row maps
//!   `namespace` to one of `TIER_CAPABILITIES`.
//!
//! ## Limits
//!
//! - Tier rows whose capability is not listed stay native (`FileSystem`,
//!   `Search`, `Storage`, `Terminal`, `Model`, `TreeView`, `NativeHost`,
//!   `OutputChannel`, `Encryption`).
//! - Namespace matching is exact against the Tier row prefix.

/// Tier capabilities served by the extension host.
pub const TIER_CAPABILITIES:&[&str] =
	&["Auth", "Debug", "SCM", "LanguageFeatures", "Tasks"];

/// Whether a Tier row marks `namespace` as ext-host owned.
pub fn Namespace(namespace:&str) -> bool {

	Common::IPC::Channel::Route::Tier.iter().any(|&(prefix, capability)| {
		prefix == namespace && TIER_CAPABILITIES.contains(&capability)
	})
}
