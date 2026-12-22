//! # LibraryMountain::RPC::CocoonService::Command: command handlers
//!
//! ## Contract
//!
//! - Declares the command domain children: `ExecuteContributedCommand`,
//!   `RegisterCommand` and `UnregisterCommand`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own command
//!   registration and execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteContributedCommand handler: dispatches a command contributed by an
/// extension.
pub mod ExecuteContributedCommand;

/// RegisterCommand handler: registers a command contributed by an extension.
pub mod RegisterCommand;

/// UnregisterCommand handler: removes a previously registered command.
pub mod UnregisterCommand;
