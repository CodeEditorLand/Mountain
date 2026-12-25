//! # LibraryMountain::Command::Bootstrap::Validation: native command argument validation
//!
//! ## Contract
//!
//! - `ValidateCommandParameters::Fn(CommandName, Argument) -> Result<(),
//!   String>`: validates the argument shape of a native command before its
//!   handler runs.
//! - `CommandProvider::ExecuteCommand` calls it for every `Native` handler and
//!   refuses invalid arguments with `CommandExecution` naming the command.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns validation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Validates the argument shape of a native command before its handler runs.
pub mod ValidateCommandParameters;
