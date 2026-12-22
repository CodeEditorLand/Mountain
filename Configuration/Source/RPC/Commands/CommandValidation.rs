//! # LibraryMountain::RPC::Commands::CommandValidation: validation placeholder
//!
//! ## Contract
//!
//! - `Struct`: unit handle for command-input validation.
//! - `new() -> Self` and `Default`: construct the handle.
//! - `MUST NOT` perform validation: the type has no validation method
//!   (mechanism: unit struct with only constructors).
//!
//! ## Limits
//!
//! - Does not validate any command input: no check exists to call.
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
