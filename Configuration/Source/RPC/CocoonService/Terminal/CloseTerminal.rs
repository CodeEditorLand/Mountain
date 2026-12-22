//! # LibraryMountain::RPC::CocoonService::Terminal::CloseTerminal: disposes a terminal PTY
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: calls
//!   `DisposeTerminal(Request.terminal_id as u64)` and returns `Empty`.
//! - Refuses a dispose failure with `Status::internal` prefixed
//!   `"close_terminal: "` after logging a warning (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not check that the terminal exists before disposing.
//! - Does not emit a terminal-exit event itself.
use tonic::{Response, Status};

use Common::{Terminal, Terminal::Provider::Trait as _};

use Vine::Generated::{CloseTerminalRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Disposes the PTY for `Request.terminal_id` and returns an empty response.
///
/// # Errors
///
/// Returns `Status::internal` when `DisposeTerminal` fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:CloseTerminalRequest,
) -> Result<Response<Empty>, Status> {

	let TerminalIdentifier = Request.terminal_id as u64;

	dev_log!(
		"cocoon",

		"[CocoonService] close_terminal: id={}",

		TerminalIdentifier
	);

	match Service.Environment.DisposeTerminal(TerminalIdentifier).await {
		Ok(()) => Ok(Response::new(Empty {})),

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] close_terminal failed id={}: {}",

				TerminalIdentifier,

				Error
			);

			Err(Status::internal(format!("close_terminal: {}", Error)))
		},
	}
}
