//! # LibraryMountain::RPC::CocoonService::Save: save-participant handler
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
//! - `Fn(<Service>, <Request>) -> Result<Response<ParticipateInSaveResponse>,
//!   Status>`: logs `Request.uri` and `Request.reason` and replies with an
//!   empty `edits` list.
//! - Refuses nothing: always returns `Ok` with no edits (mechanism: no error
//!   path).
//!
//! ## Limits
//!
//! - Does not run extension save participants or apply edits;
//!   `ParticipateInSaveResponse.edits` is always empty.
//! - Does not inspect `Request` fields other than `uri` and `reason`.
use tonic::{Response, Status};
use Vine::Generated::{ParticipateInSaveRequest, ParticipateInSaveResponse};

use super::CocoonServiceImpl;
use crate::dev_log;

/// Logs the save-participation request and replies with no edits.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	req:ParticipateInSaveRequest,
) -> Result<Response<ParticipateInSaveResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Participating in save for: {:?}",
		req.uri
	);

	// Save participants are extension-registered onWillSaveTextDocument
	// handlers; this handler currently returns no edits.
	dev_log!(
		"cocoon",
		"[CocoonService] Save reason: {:?}, uri: {:?}",
		req.reason,
		req.uri
	);

	Ok(Response::new(ParticipateInSaveResponse { edits:Vec::new() }))
}
