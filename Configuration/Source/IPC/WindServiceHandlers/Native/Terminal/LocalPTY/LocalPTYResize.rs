//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYResize: resize a PTY
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads `[id, cols,
//!   rows]` or `{id, cols, rows}` (defaults `80`x`24`) and calls
//!   `ResizeTerminal`.
//! - `MUST` clamp `cols` and `rows` to at least `1`.
//! - `MUST` return `null` without calling the provider when the id is `0`.
//! - Refuses provider resize errors by logging a warning and returning `null`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Casts `cols` and `rows` to `u16`, so larger values wrap.
//! - Does not retry a failed resize.
//! - Never returns `Err`.

/// Resizes the PTY identified by the first argument and returns `null`.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let (TerminalID, Columns, Rows) = {
		let First = M!(Arguments |> First |> Clone |> Default);

		if First.is_object() {
			(
				M!(First |> Key("id") |> Numbered |> Default),
				M!(First |> Key("cols") |> Numbered |> Or(80)) as u16,
				M!(First |> Key("rows") |> Numbered |> Or(24)) as u16,
			)
		} else {
			(
				ArgU64(&Arguments, 0),
				ArgU64Or(&Arguments, 1, 80) as u16,
				ArgU64Or(&Arguments, 2, 24) as u16,
			)
		}
	};

	if TerminalID == 0 {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Terminal:LocalPTYResize",
			),
		);
	}

	let Columns = if Columns == 0 { 1 } else { Columns };

	let Rows = if Rows == 0 { 1 } else { Rows };

	let Provider: Arc<dyn Terminal::Provider::TerminalProviderTrait> =
		RunTime.Environment.Require();

	match Provider.ResizeTerminal(TerminalID, Columns, Rows).await {
		Ok(_) => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Terminal:LocalPTYResize",
				),
			)
		},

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

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Terminal:LocalPTYResize",
				),
			)
		},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::{
		ArgU64::Fn as ArgU64,
		ArgU64Or::Fn as ArgU64Or,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
