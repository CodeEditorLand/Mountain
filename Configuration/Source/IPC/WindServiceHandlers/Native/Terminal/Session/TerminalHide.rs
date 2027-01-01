//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalHide: hide a terminal panel
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: hides the terminal
//!   id in `Arguments[0]` and returns `null`.
//! - `MUST NOT` dispose the underlying PTY; `TerminalShow` can reopen the same
//!   session.
//! - Refuses hide failures when `HideTerminal` returns `Err` (mechanism:
//!   `Result` via `Context("terminal:hide failed")`).
//!
//! ## Limits
//!
//! - Treats a missing or non-integer id as `0`.
//! - Does not verify that the terminal exists.

/// Hides the terminal named by the first argument without disposing it.
///
/// # Errors
///
/// Returns `Err` when the provider fails to hide the terminal.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = ArgU64(&Arguments, 0);

	M!(RunTime
		.Environment
		.HideTerminal(TerminalID)
		.await
		.map(|()| Value::Null)
		|> Context("terminal:hide failed"))
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgU64::Fn as ArgU64,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
