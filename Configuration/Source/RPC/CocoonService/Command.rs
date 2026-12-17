//! # Mountain::RPC::CocoonService::Command: command handlers
//!
//! ## What this is
//!
//! Command-domain handlers for `CocoonService`:
//! `ExecuteContributedCommand::Fn`, `RegisterCommand::Fn` and
//! `UnregisterCommand::Fn`; it declares all three children and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own command
//!   registration.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteContributedCommand handler: dispatches a command contributed by an
/// extension.
pub mod ExecuteContributedCommand;

/// RegisterCommand handler: registers a command contributed by an extension.
pub mod RegisterCommand;

/// UnregisterCommand handler: removes a previously registered command.
pub mod UnregisterCommand;
