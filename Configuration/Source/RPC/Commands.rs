//! # Mountain::RPC::Commands: command-registration RPC service
//!
//! ## What this is
//!
//! Command-registration RPC service with three children: `CommandService` (impl
//! handle), `CommandValidation` (input checks) and `Command` (the DTO).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Command DTO: describes a registered command with id, title, and optional
/// description.
pub mod Command;

/// Command service: registers, finds, and executes commands on behalf of the
/// extension host.
pub mod CommandService;

/// Command validation: checks command input before dispatch.
pub mod CommandValidation;
