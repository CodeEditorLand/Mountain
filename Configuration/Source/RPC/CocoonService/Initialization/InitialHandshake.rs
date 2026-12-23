//! # LibraryMountain::RPC::CocoonService::Initialization::InitialHandshake: ready ping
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: logs the
//!   handshake ping and replies `Empty`.
//! - `MUST` reply `Ok(Empty)` without reading the request or service
//!   (mechanism: no error path).
//!
//! ## Limits
//!
//! - Does not send init-extension-host data or call `InitExtensionHost`; that
//!   handler owns the init payload.
//! - Never returns `Err`.
use tonic::{Response, Status};
use Vine::Generated::Empty;

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Log the handshake ping and reply `Empty`.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	_Request:Empty,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Initial handshake received from Cocoon"
	);

	Ok(Response::new(Empty {}))
}
