//! # Mountain::RPC::SCM: source-control RPC placeholder
//!
//! ## What this is
//!
//! Placeholder for source-control-management RPC (git repo discovery, change
//! tracking, commit/push); `Struct` compiles only with the `scm-support`
//! feature.
//!
//! ## What it refuses
//!
//! - SCM operations without the `scm-support` feature: the type is absent.
/// Source-control-management service handle.
#[cfg(feature = "scm-support")]
pub struct Struct;

/// Creates a new `Struct`.
#[cfg(feature = "scm-support")]
impl Struct {
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "scm-support")]
impl Default for Struct {
	fn default() -> Self { Self::new() }
}
