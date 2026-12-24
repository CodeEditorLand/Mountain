//! # LibraryMountain::RPC::Service::Commands: command-registration RPC service
//!
//! ## Contract
//!
//! - Declares the command-registration children: `Command` (the definition DTO)
//!   and `CommandValidation` (the input-check handle).
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one command
//!   concern.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Command DTO: describes a registered command with id, title, and optional
/// description.
pub mod Command;

/// Command validation: command-input validation handle.
pub mod CommandValidation;
