//! # LibraryMountain::RPC::Commands::CommandService: command registry
//!
//! ## Contract
//!
//! - `Struct`: command registry backed by a private `HashMap<String, String>`.
//! - `new() -> Self` and `Default`: create an empty registry.
//! - `MUST NOT` expose the map: `commands` is private and has no accessor
//!   (mechanism: private field).
//!
//! ## Limits
//!
//! - Does not register, find or execute commands: no method reads or writes
//!   `commands`.
//! - Does not validate input: that belongs to `CommandValidation`.
use std::collections::HashMap;

/// Command registry backed by a private `commands` map.
pub struct Struct {

	/// In-memory command map; no method reads or writes it.
	commands:HashMap<String, String>,
}

impl Struct {

	/// Creates a new empty command registry.
	pub fn new() -> Self { Self { commands:HashMap::new() } }
}

impl Default for Struct {

	/// Returns an empty command registry.
	fn default() -> Self { Self::new() }
}
