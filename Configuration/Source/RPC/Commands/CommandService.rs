//! # Mountain::RPC::Commands::CommandService: command registry
//!
//! ## What this is
//!
//! Command registration and execution service backed by an in-memory
//! `commands` map, with `new`/`Default`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: registry only; execution validation belongs to
//!   `CommandValidation`.
use std::collections::HashMap;

/// Command registration and execution service.
pub struct Struct {
	commands:HashMap<String, String>,
}

/// Creates a new command service.
impl Struct {
	pub fn new() -> Self { Self { commands:HashMap::new() } }
}

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
