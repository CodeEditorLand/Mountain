//! # Mountain::IPC::WindServiceHandlers::Terminal::LocalPTYResize
//!
//! ## What this is
//!
//! Wire method `localPty:resize`: forwards a resize (SIGWINCH) to the PTY
//! master via `ResizeTerminal`; accepts `[id, cols, rows]` or `{id, cols,
//! rows}` (defaults 80×24) and clamps cols/rows to ≥ 1 because portable-pty
//! crashes on 0×0 during pane drag-storms.
//!
//! ## What it refuses
//!
//! - Id `0`: `null`; resize failures on disposed terminals: logged and `null`
//!   so the workbench resize loop continues.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Terminal,
	Terminal::Provider::Trait as _,
};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
		arg_u64,
		arg_u64_or,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let (TerminalID, Columns, Rows) = {
		let First = M!(Arguments |> First |> Clone |> Default);

		if First.is_object() {
			let ID = M!(First |> Key("id") |> Numbered |> Default);

			let C = M!(First |> Key("cols") |> Numbered |> Or(80)) as u16;

			let R = M!(First |> Key("rows") |> Numbered |> Or(24)) as u16;

			(ID, C, R)
		} else {
			let ID = arg_u64(&Arguments, 0);

			let C = arg_u64_or(&Arguments, 1, 80) as u16;

			let R = arg_u64_or(&Arguments, 2, 24) as u16;

			(ID, C, R)
		}
	};

	if TerminalID == 0 {
		return Ok(Value::Null);
	}

	let Columns = if Columns == 0 { 1 } else { Columns };

	let Rows = if Rows == 0 { 1 } else { Rows };

	let Provider:Arc<dyn Terminal::Provider::Trait> =
		RunTime.Environment.Require();

	match Provider.ResizeTerminal(TerminalID, Columns, Rows).await {
		Ok(_) => Ok(Value::Null),

		Err(Error) => {
			// Resize on a disposed terminal is a common race during shutdown -
			// the workbench layout pass fires after `exit`, the PTY closes, and
			// the resize call lands on a dropped master. Log at warn, return
			// Null so the workbench's resize loop continues instead of
			// stalling.
			dev_log!(
				"terminal",
				"warn: localPty:resize id={} cols={} rows={} failed: {}",
				TerminalID,
				Columns,
				Rows,
				Error
			);

			Ok(Value::Null)
		},
	}
}
