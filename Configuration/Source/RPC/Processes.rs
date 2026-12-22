//! # LibraryMountain::RPC::Processes: child-process RPC placeholder
//!
//! ## Contract
//!
//! - `Struct`: child-process service handle; compiled only when the
//!   `child-processes` feature is enabled (mechanism: `#[cfg]` feature gate).
//! - `new() -> Self` and `Default`: construct the unit handle.
//!
//! ## Limits
//!
//! - Does not implement spawn, stdio or signal operations: the handle has no
//!   methods beyond `new`.
//! - Nothing is exported without the `child-processes` feature.
/// Child-process management service handle.
#[cfg(feature = "child-processes")]
pub struct Struct;

#[cfg(feature = "child-processes")]
impl Struct {

	/// Creates a new child-process handle.
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "child-processes")]
impl Default for Struct {

	/// Returns a child-process handle.
	fn default() -> Self { Self::new() }
}
