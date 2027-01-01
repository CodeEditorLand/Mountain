//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText: write to a PTY
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: writes the string
//!   in `Arguments[1]` to the stdin of terminal id `Arguments[0]` and returns
//!   `null`.
//! - Refuses a missing or non-integer id when `Arguments[0]` is absent or not a
//!   `u64` (mechanism: `Result` via `ok_or_else`).
//! - Refuses send failures when `SendTextToTerminal` returns `Err` (mechanism:
//!   `Result` via `Context("terminal:sendText failed")`).
//!
//! ## Limits
//!
//! - Treats a missing or non-string text argument as an empty string.
//! - Does not check that the terminal id exists before sending.

/// Writes text to the stdin of the terminal named by the first argument.
///
/// # Errors
///
/// Returns `Err` when the id is missing or not a `u64`, or when the provider
/// fails to send the text.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let TerminalID =
		Arguments.first().and_then(|V| V.as_u64()).ok_or_else(|| {
			"terminal:sendText requires terminal_id as first argument"
				.to_string()
		})?;

	let Text = ArgString(&Arguments, 1);

	M!(RunTime
		.Environment
		.SendTextToTerminal(TerminalID, Text)
		.await
		.map(|()| Value::Null)
		|> Context("terminal:sendText failed"))
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
