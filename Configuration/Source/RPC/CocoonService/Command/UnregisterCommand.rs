//! # LibraryMountain::RPC::CocoonService::Command::UnregisterCommand: command removal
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: unregisters
//!   `Request.command_id` from the Mountain command executor with an empty
//!   extension id and replies `Empty`.
//! - Refuses an unregister failure by logging a warning and still returning
//!   `Empty` (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not report failure to the caller; gRPC always sees `Ok(Empty)`.
//! - Does not supply an extension id, so removal does not check ownership.
use Common::Command::{Executor, Executor::Trait as _};
use tonic::{Response, Status};
use Vine::Generated::{Empty, UnregisterCommandRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Unregisters a Cocoon-contributed command and replies `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:UnregisterCommandRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Unregistering command '{}'",
		Request.command_id
	);

	match Service
		.Environment
		.UnregisterCommand(String::new(), Request.command_id.clone())
		.await
	{
		Ok(()) => {
			dev_log!(
				"cocoon",
				"[CocoonService] Command removed: {}",
				Request.command_id
			)
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] Failed to unregister command '{}': {:?}",
				Request.command_id,
				Error
			)
		},
	}

	Ok(Response::new(Empty {}))
}
