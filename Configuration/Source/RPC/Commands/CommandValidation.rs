//! # LibraryMountain::RPC::Commands::CommandValidation: legacy validation placeholder
//!
//! ## Contract
//!
//! - `Struct`: unit handle for command-input validation.
//! - `new() -> Self` and `Default`: construct the handle.
//! - `MUST NOT` perform validation: the type has no validation method
//!   (mechanism: unit struct with only constructors).
//! - Legacy/unreachable: no live caller references this module; command
//!   validation is `Command::Bootstrap::ValidateCommandParameters` at execution
//!   time. Retained as dead scaffolding only.
//!
//! ## Limits
//!
//! - Does not validate any command input: no check exists to call.
//! - Unreachable dead scaffolding: no production or test source constructs this
//!   handle.
/// Command validation handle; a unit struct with no validation logic.
pub struct Struct;

impl Struct {
	/// Creates a new validation handle.
	pub fn new() -> Self { Self {} }
}

impl Default for Struct {
	/// Returns a validation handle.
	fn default() -> Self { Self::new() }
}
