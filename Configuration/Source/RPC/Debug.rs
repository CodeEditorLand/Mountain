//! # Mountain::RPC::Debug: DAP placeholder
//!
//! ## What this is
//!
//! Debug-Adapter-Protocol RPC service placeholder; not yet wired and all
//! exports are `cfg`-gated behind the `debug-protocol` feature.
//!
//! ## What it refuses
//!
//! - DAP operations without the `debug-protocol` feature: the type is absent.
/// Debug-Adapter-Protocol service handle.
#[cfg(feature = "debug-protocol")]
pub struct Struct;

/// Creates a new `Struct`.
#[cfg(feature = "debug-protocol")]
impl Struct {
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "debug-protocol")]
impl Default for Struct {
	fn default() -> Self { Self::new() }
}
