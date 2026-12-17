//! # Mountain::RPC::Processes: child-process RPC placeholder
//!
//! ## What this is
//!
//! Placeholder for child-process RPC (spawn, stdio, signals); not yet wired
//! and all exports are `cfg`-gated behind the `child-processes` feature.
//!
//! ## What it refuses
//!
//! - Process operations without `child-processes`: the type is absent.
/// Child-process management service handle.
#[cfg(feature = "child-processes")]
pub struct Struct;

/// Creates a new `Struct`.
#[cfg(feature = "child-processes")]
impl Struct {
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "child-processes")]
impl Default for Struct {
	fn default() -> Self { Self::new() }
}
