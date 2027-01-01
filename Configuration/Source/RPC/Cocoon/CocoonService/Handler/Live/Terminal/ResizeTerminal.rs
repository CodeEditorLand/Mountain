//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal::ResizeTerminal: resizes a terminal
//!
//! ## Contract
//!
//! - Live path: the `terminal.resize` notification reaches this handler through
//!   `GenericNotification::TerminalResize`; `Vine.proto` has no typed resize
//!   RPC, so the generic notification is its only caller.
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: clamps
//!   `cols` and `rows` to at least 1, casts them to `u16`, calls the terminal
//!   provider's `ResizeTerminal`, emits `sky://terminal/resize` with `{cols,
//!   id, rows}` and returns `Empty`.
//! - `MUST` still emit the resize event and return `Empty` when the provider
//!   resize fails (mechanism: `match` logs the error and falls through).
//!
//! ## Limits
//!
//! - Casts clamped dimensions to `u16`, truncating values above 65535.
//! - Does not report provider resize or emit failures to the caller.
//! - Does not verify that the terminal exists.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Resizes the PTY and emits `sky://terminal/resize` for the Sky panel.
pub async fn Fn(
	Service: &CocoonCocoonService,

	Request: ResizeTerminalRequest,
) -> Result<Response<Empty>, Status> {
	let TerminalID = Request.terminal_id;

	let Cols = Request.cols.max(1) as u16;

	let Rows = Request.rows.max(1) as u16;

	dev_log!(
		"cocoon",
		"[CocoonService] resize_terminal id={} cols={} rows={}",
		TerminalID,
		Cols,
		Rows
	);

	// Resize the actual PTY (sends SIGWINCH so readline/zsh repaint).

	match {
		let Eliminated: std::sync::Arc<
			dyn Terminal::Provider::TerminalProviderTrait,
		> = Service.Environment.Require();

		Eliminated
	}
	.ResizeTerminal(TerminalID.into(), Cols, Rows)
	.await
	{
		Ok(_) => {},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] resize_terminal id={} failed: {}",
				TerminalID,
				Error
			);
		},
	}

	// Notify Sky so xterm.js reflows its viewport.
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,
		"sky://terminal/resize",
		json!({ "cols": Cols, "id": TerminalID, "rows": Rows }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;
use tonic::{Response, Status};
use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};
use Vine::Generated::{Empty, ResizeTerminalRequest};

use crate::{RPC::CocoonService::CocoonCocoonService, dev_log};
