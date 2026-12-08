//! Command-domain handlers for `CocoonService`.
//! `ExecuteContributedCommand::Fn`, `RegisterCommand::Fn`,
//! `UnregisterCommand::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ExecuteContributedCommand handler: dispatches a command contributed by an
/// extension.
pub mod ExecuteContributedCommand;

/// RegisterCommand handler: registers a command contributed by an extension.
pub mod RegisterCommand;

/// UnregisterCommand handler: removes a previously registered command.
pub mod UnregisterCommand;
