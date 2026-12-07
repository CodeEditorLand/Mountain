//! `resize_terminal` gRPC endpoint. Resizes the PTY backing a terminal so
//! the shell receives SIGWINCH and readline/shells repaint correctly. Also
//! emits `sky://terminal/resize` so the Sky xterm.js panel reflows its
//! viewport to match.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use CommonLibrary::{
	Environment::Requires::Trait as _,
	Terminal,
	Terminal::Provider::Trait as _,
};
use ::Vine::Generated::{Empty, ResizeTerminalRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ResizeTerminalRequest,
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
	let Provider:std::sync::Arc<dyn Terminal::Provider::Trait> =
		Service.environment.Require();

	match Provider.ResizeTerminal(TerminalID.into(), Cols, Rows).await {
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
	let _ = Service.environment.ApplicationHandle.emit(
		"sky://terminal/resize",
		json!({ "id": TerminalID, "cols": Cols, "rows": Rows }),
	);

	Ok(Response::new(Empty {}))
}
