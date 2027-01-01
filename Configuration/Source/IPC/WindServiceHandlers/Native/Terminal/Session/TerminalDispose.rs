//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose: close a PTY
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: disposes the
//!   terminal id in `Arguments[0]` and returns `null`.
//! - `MUST` be idempotent: unknown ids succeed without error.
//! - Refuses a missing or non-integer id when `Arguments[0]` is absent or not a
//!   `u64` (mechanism: `Result` via `ok_or_else`).
//! - Refuses dispose failures when `DisposeTerminal` returns `Err` (mechanism:
//!   `Result` via `Context("terminal:dispose failed")`).
//!
//! ## Limits
//!
//! - Does not wait for or verify child-process exit beyond dropping the PTY
//!   handle.
//! - Does not distinguish an already-disposed id from a never-seen id.

/// Disposes the terminal named by the first argument and returns `null`.
///
/// # Errors
///
/// Returns `Err` when the id is missing or not a `u64`, or when the provider
/// fails to dispose the terminal.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let TerminalID =
		Arguments.first().and_then(|V| V.as_u64()).ok_or_else(|| {
			"terminal:dispose requires terminal_id as first argument"
				.to_string()
		})?;

	M!(RunTime
		.Environment
		.DisposeTerminal(TerminalID)
		.await
		.map(|()| Value::Null)
		|> Context("terminal:dispose failed"))
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
