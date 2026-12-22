//! # LibraryMountain::RPC::CocoonService::Save: save-participant handler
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
