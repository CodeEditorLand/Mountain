//! # LibraryMountain::RPC::CocoonService::Command::RegisterCommand: command registration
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: registers
//!   `Request.command_id` for `Request.extension_id` with the Mountain command
//!   executor and replies `Empty`.
//! - Refuses a registration failure by logging a warning and still returning
//!   `Empty` (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not report failure to the caller; gRPC always sees `Ok(Empty)`.
//! - Does not validate the command id or title.
use Common::Command::{Executor, Executor::Trait as _};
use tonic::{Response, Status};
use Vine::Generated::{Empty, RegisterCommandRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers a Cocoon-contributed command and replies `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterCommandRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Registering command '{}' from extension '{}'",
		Request.command_id,
		Request.extension_id
	);

	match Service
		.Environment
		.RegisterCommand(
			Request.extension_id.clone(),
			Request.command_id.clone(),
		)
		.await
	{
		Ok(()) => {
			dev_log!(
				"cocoon",
				"[CocoonService] Command registered: id={}, title={:?}",
				Request.command_id,
				Request.title
			)
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] Failed to register command '{}': {:?}",
				Request.command_id,
				Error
			)
		},
	}

	Ok(Response::new(Empty {}))
}
