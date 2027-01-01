//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate: spawn a PTY
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: spawns a terminal
//!   through `RunTime.Environment.CreateTerminal` with the options in
//!   `Arguments[0]` and returns the provider response.
//! - Refuses spawn failures when `CreateTerminal` returns `Err` (mechanism:
//!   `Result` via `Context("terminal:create failed")`).
//!
//! ## Limits
//!
//! - Does not validate the option object.
//! - Does not strip the response to a bare id; `LocalPTYCreateProcess` does.

/// Spawns a new terminal from the first argument and returns the provider
/// response.
///
/// # Errors
///
/// Returns `Err` when the provider fails to create the terminal.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Options = ArgVal(&Arguments, 0);

	M!(RunTime
		.Environment
		.CreateTerminal(Options)
		.await
		|> Context("terminal:create failed"))
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgVal::Fn as ArgVal,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
