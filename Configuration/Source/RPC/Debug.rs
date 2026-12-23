//! # LibraryMountain::RPC::Debug: legacy DAP placeholder
//!
//! ## Contract
//!
//! - `Struct`: Debug-Adapter-Protocol service handle; compiled only when the
//!   `debug-protocol` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `new() -> Self` and `Default`: construct the unit handle.
//! - Legacy/unreachable: no live caller references `RPC::Debug`; the debug flow
//!   is the `Environment::DebugProvider`/
//!   `Track::Effect::CreateEffectForRequest::Debug` family and the
//!   `ExtHostDebugService` reverse routes. The module is retained only so the
//!   `debug-protocol` feature flag still compiles and can be removed together
//!   with the feature in a later release.
//!
//! ## Limits
//!
//! - Does not implement any DAP operation: the handle has no methods beyond
//!   `new`.
//! - Nothing is exported without the `debug-protocol` feature.
//! - Unreachable dead scaffolding: no production or test source constructs this
//!   handle.
/// Debug-Adapter-Protocol service handle.
#[cfg(feature = "debug-protocol")]
pub struct Struct;

#[cfg(feature = "debug-protocol")]
impl Struct {
	/// Creates a new DAP handle.
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "debug-protocol")]
impl Default for Struct {
	/// Returns a DAP handle.
	fn default() -> Self { Self::new() }
}
