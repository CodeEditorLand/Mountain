//! # LibraryMountain::RPC::Debug: DAP placeholder
//!
//! ## Contract
//!
//! - `Struct`: Debug-Adapter-Protocol service handle; compiled only when the
//!   `debug-protocol` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `new() -> Self` and `Default`: construct the unit handle.
//!
//! ## Limits
//!
//! - Does not implement any DAP operation: the handle has no methods beyond
//!   `new`.
//! - Nothing is exported without the `debug-protocol` feature.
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
