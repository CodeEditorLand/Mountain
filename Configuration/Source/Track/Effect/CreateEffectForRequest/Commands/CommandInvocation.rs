//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::CommandInvocation: parsed command invocation
//!
//! ## Contract
//!
//! - `CommandsCommandInvocation`: one parsed command invocation: the command
//!   id/args plus the Cocoon `ExtHostCommands` fallback shape the
//!   `VSCodeAPI/commands/executeCommand` tile produced.
//!
//! ## Limits
//!
//! - Carries the parsed wire values only; no execution or validation.

/// One parsed command invocation: the command id/args plus the Cocoon
/// `ExtHostCommands` fallback shape the `VSCodeAPI/commands/executeCommand`
/// tile produced.
pub(crate) struct CommandsCommandInvocation {
	/// Command id to execute.
	pub(crate) CommandID: String,

	/// Arguments passed to the command.
	pub(crate) Args: Value,

	/// Cocoon proxy method used when Mountain's registry does not know the id.
	pub(crate) FallbackMethod: String,

	/// Parameters for the Cocoon fallback proxy.
	pub(crate) FallbackParams: Value,

	/// Timeout in milliseconds for the fallback proxy.
	pub(crate) FallbackTimeout: u64,
}

use serde_json::Value;
