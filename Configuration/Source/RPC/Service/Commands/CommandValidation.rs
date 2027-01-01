//! # LibraryMountain::RPC::Service::Commands::CommandValidation: command-input validation handle
//!
//! ## Contract
//!
//! - `CommandsCommandValidation`: unit handle for command-input validation.
//! - `New::Fn() -> Self` (`new`) and `ImplDefault`: construct the handle.
//! - `Validate::Fn(&self, <CommandName>, <Argument>) -> Result<(), String>`:
//!   validates a native command's argument shape by delegating to the canonical
//!   `Command::Bootstrap::Validation::ValidateCommandParameters::Fn`, so this
//!   RPC handle and the execution-time validator agree on every parameter
//!   contract.
//!
//! ## Limits
//!
//! - Unknown/proxied commands have no local parameter contract and are
//!   accepted, matching the canonical validator.
//! - The handle is stateless; it keeps no command registry or validation cache.
/// Command validation handle delegating to the canonical validator.
pub struct CommandsCommandValidation;

pub mod New;

pub mod ImplDefault;

pub mod Validate;
