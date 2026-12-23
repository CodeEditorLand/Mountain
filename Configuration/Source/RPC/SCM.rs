//! # LibraryMountain::RPC::SCM: legacy source-control RPC placeholder
//!
//! ## Contract
//!
//! - `Struct`: source-control-management service handle; compiled only when the
//!   `scm-support` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `new() -> Self` and `Default`: construct the unit handle.
//! - Legacy/unreachable: no live caller references `RPC::SCM`; the real SCM
//!   service is the MainThread SCM effect family and the `$scm:*` routes. The
//!   module is retained only so the `scm-support` feature flag still compiles
//!   and can be removed together with the feature in a later release.
//!
//! ## Limits
//!
//! - Does not implement repository discovery, change tracking, commit or push:
//!   the handle has no methods beyond `new`.
//! - Nothing is exported without the `scm-support` feature.
//! - Unreachable dead scaffolding: no production or test source constructs this
//!   handle.
/// Source-control-management service handle.
#[cfg(feature = "scm-support")]
pub struct Struct;

#[cfg(feature = "scm-support")]
impl Struct {
	/// Creates a new SCM handle.
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "scm-support")]
impl Default for Struct {
	/// Returns an SCM handle.
	fn default() -> Self { Self::new() }
}
