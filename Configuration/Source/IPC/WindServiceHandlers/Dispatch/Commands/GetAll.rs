//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Commands::GetAll: command listing
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String>`: returns
//!   the identifiers of all registered commands as a JSON array.
//! - Refuses registry failures with `"commands:getAll failed: <error>"`
//!   (mechanism: `Result` / `Context`).
//!
//! ## Limits
//!
//! - Does not filter or sort the returned identifiers.

/// Returns all registered command identifiers as JSON.
///
/// # Errors
///
/// Returns an error when the command registry cannot list its commands.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	use Common::Command::{Executor, Executor::CommandExecutor as _};

	Ok(json!(M!(RunTime
		.Environment
		.GetAllCommands()
		.await
		|> Context("commands:getAll failed"))?))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
