//! # Mountain::RPC::Terminals: terminal-emulation placeholder
//!
//! ## What this is
//!
//! Placeholder for terminal-emulation RPC (PTY + shell integration); not yet
//! wired and all exports are `cfg`-gated behind the `terminals` feature.
//!
//! ## What it refuses
//!
//! - Terminal operations without `terminals`: the type is absent.
/// Terminal-emulation service handle.
#[cfg(feature = "terminals")]
pub struct Struct;

/// Creates a new `Struct`.
#[cfg(feature = "terminals")]
impl Struct {
	pub fn new() -> Self { Struct }
}

#[cfg(feature = "terminals")]
impl Default for Struct {
	fn default() -> Self { Self::new() }
}
