//! # Mountain::RPC::Commands::CommandValidation: validation placeholder
//!
//! ## What this is
//!
//! Command-input validation service handle; currently a placeholder `Struct`
//! with `new`/`Default`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: no validation logic yet.
/// Command validation service handle.
pub struct Struct;

/// Creates a new `Struct`.
impl Struct {
	pub fn new() -> Self { Self {} }
}

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
