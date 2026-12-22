//! # LibraryMountain::RPC::SCM: source-control RPC placeholder
//!
//! ## Contract
//!
//! - `Struct`: source-control-management service handle; compiled only when the
//!   `scm-support` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `new() -> Self` and `Default`: construct the unit handle.
//!
//! ## Limits
//!
//! - Does not implement repository discovery, change tracking, commit or push:
//!   the handle has no methods beyond `new`.
//! - Nothing is exported without the `scm-support` feature.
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
