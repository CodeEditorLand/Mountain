//! # LibraryMountain::RPC::CocoonService::Terminal::TerminalInput: sends terminal input
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: lossily
//!   decodes `Request.data` as UTF-8, calls
//!   `SendTextToTerminal(Request.terminal_id as u64, <Text>)` and returns
//!   `Empty`.
//! - Refuses a send failure with `Status::not_found` prefixed `"terminal_input:
//!   "` after logging a warning (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Invalid UTF-8 is replaced with U+FFFD, not rejected.
//! - Does not distinguish a missing terminal from another send failure: all map
//!   to `Status::not_found`.
use tonic::{Response, Status};
use Common::{Terminal, Terminal::Provider::Trait as _};
use Vine::Generated::{Empty, TerminalInputRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Sends lossy-decoded input to the PTY for `Request.terminal_id`.
///
/// # Errors
///
/// Returns `Status::not_found` when `SendTextToTerminal` fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalInputRequest,
) -> Result<Response<Empty>, Status> {
	let TerminalIdentifier = Request.terminal_id as u64;

	dev_log!(
		"cocoon",
		"[CocoonService] terminal_input: id={} bytes={}",
		TerminalIdentifier,
		Request.data.len()
	);

	match Service
		.Environment
		.SendTextToTerminal(
			TerminalIdentifier,
			String::from_utf8_lossy(&Request.data).into_owned(),
		)
		.await
	{
		Ok(()) => Ok(Response::new(Empty {})),

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] terminal_input failed id={}: {}",
				TerminalIdentifier,
				Error
			);

			Err(Status::not_found(format!("terminal_input: {}", Error)))
		},
	}
}
