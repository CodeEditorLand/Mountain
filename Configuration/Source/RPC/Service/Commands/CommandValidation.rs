//! # LibraryMountain::RPC::Service::Commands::CommandValidation: legacy validation placeholder
//!
//! ## Contract
//!
//! - `Struct`: unit handle for command-input validation.
//! - `New::Fn() -> Self` (`new`) and `ImplDefault`: construct the handle.
//! - `MUST NOT` perform validation: the type has no validation method
//!   (mechanism: unit struct with only constructors).
//! - Legacy/unreachable: no live caller references this module; command
//!   validation is
//!   `Command::Bootstrap::Validation::ValidateCommandParameters::Fn` at
//!   execution time. Retained as dead scaffolding only.
//!
//! ## Limits
//!
//! - Does not validate any command input: no check exists to call.
//! - Unreachable dead scaffolding: no production or test source constructs this
//!   handle.
/// Command validation handle; a unit struct with no validation logic.
pub struct Struct;

pub mod New;

pub mod ImplDefault;
