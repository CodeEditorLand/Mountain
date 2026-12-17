//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYCreateProcess
//!
//! ## What this is
//!
//! Wire method `localPty:createProcess`: calls `TerminalCreate` and strips the
//! reply down to the bare integer id VS Code's `Promise<number>` expects (the
//! full `{id,name,pid}` object breaks `_ptys.get(<integer>)` lookups).
//!
//! ## What it refuses
//!
//! - A response without a positive id: logged and returned as
//!   `"localPty:createProcess: CreateTerminal returned no terminal id …"`;
//!   create errors propagate.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Terminal::TerminalCreate::Fn as TerminalCreate,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	match TerminalCreate(RunTime, Arguments).await {
		Ok(Response) => {
			let TerminalIDOption = M!(Response |> Key("id") |> Numbered);

			match TerminalIDOption {
				Some(TerminalID) if TerminalID > 0 => {
					Ok(serde_json::json!(TerminalID))
				},

				Some(_) | None => {
					// Defensive: if `CreateTerminal` returned without a usable
					// id (shape drift or
					// `GetNextTerminalIdentifier` regression),
					// surface an error so the workbench binds `LocalPty(0,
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
