//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::TerminalShow: show a terminal
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: shows terminal id
//!   `Arguments[0]` with the `preserveFocus` flag `Arguments[1]` and returns
//!   `null`.
//! - Refuses show failures when `ShowTerminal` returns `Err` (mechanism:
//!   `Result` via `Context("terminal:show failed")`).
//!
//! ## Limits
//!
//! - Treats missing or non-integer arguments as id `0` and `preserveFocus`
//!   `false`.
//! - Does not verify that the terminal exists.

/// Shows the terminal named by the first argument and returns `null`.
///
/// # Errors
///
/// Returns `Err` when the provider fails to show the terminal.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = ArgU64(&Arguments, 0);

	let PreserveFocus = ArgBool(&Arguments, 1);

	M!(RunTime
		.Environment
		.ShowTerminal(TerminalID, PreserveFocus)
		.await
		.map(|()| Value::Null)
		|> Context("terminal:show failed"))
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{
		ArgBool::Fn as ArgBool,
		ArgU64::Fn as ArgU64,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
