//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess: id-only reply
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: calls
//!   `TerminalCreate` with `waitForStart: true` injected into the options
//!   object and returns its `id` as a bare JSON number.
//! - `MUST` set `waitForStart: true` so the provider buffers PTY output until
//!   `localPty:start` replays it, after the workbench has registered the PTY.
//! - Refuses a response without a positive id when `id` is absent or not a
//!   positive integer (mechanism: `Result` via `Err(format!(...))`).
//! - Refuses create failures by propagating the `TerminalCreate` error
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not spawn a terminal itself; it delegates to `TerminalCreate`.
//! - Does not repair or retry a missing id; it surfaces an error instead.

/// Creates a terminal and returns only its positive integer id.
///
/// # Errors
///
/// Returns `Err` when `TerminalCreate` fails or its response has no positive
/// id.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	mut Arguments:Vec<Value>,
) -> Result<Value, String> {
	// The workbench inserts the `LocalPty` into `_ptys` only after this RPC
	// resolves, so PTY output emitted before `localPty:start` would be dropped
	// by its `onProcessData` handler (`_ptys.get(id)?.handleData(...)`). Ask
	// the provider to buffer output until `Local_PTY_Start` replays it.
	if let Some(Value::Object(Options)) = Arguments.get_mut(0) {
		Options.insert("waitForStart".to_string(), Value::Bool(true));
	}

	match TerminalCreate(RunTime, Arguments).await {
		Ok(Response) => {
			match M!(Response |> Key("id") |> Numbered) {
				Some(TerminalID) if TerminalID > 0 => {
					Ok(serde_json::json!(TerminalID))
				},

				Some(_) | None => {
					// Defensive: if `CreateTerminal` returned without a usable
					// id (shape drift or
					// `GetNextTerminalIdentifier` regression),
					// surface an error so the workbench binds `LocalPTY(0,
					// ...)` and every subsequent `_proxy.input(0, data)` fails
					// loudly.
					dev_log!(
						"terminal",
						"error: [localPty:createProcess] CreateTerminal \
						 returned no usable id; response={:?}",
						Response
					);

					Err(format!(
						"localPty:createProcess: CreateTerminal returned no \
						 terminal id (response={})",
						Response
					))
				},
			}
		},

		Err(Error) => Err(Error),
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn as TerminalCreate,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
