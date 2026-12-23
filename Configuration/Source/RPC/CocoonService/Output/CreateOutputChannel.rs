//! # LibraryMountain::RPC::CocoonService::Output::CreateOutputChannel: output channel creation
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, CreateOutputChannelRequest) ->
//!   Result<Response<CreateOutputChannelResponse>, Status>`: emits
//!   `sky://output/create` with `{ id, name }` both set to `Request.name` and
//!   returns `channel_id` equal to `Request.name`.
//! - `MUST` send `{ id, name }` rather than `{ channel }` so Sky can key its
//!   output map.
//!
//! ## Limits
//!
//! - Does not report emission failure: the `emit` error is discarded with `let
//!   _ =` and `Ok` is always returned.
//!
//! Because: Sky's `InstallEditorAndOutput.ts` destructures `{ id, name }`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{
	CreateOutputChannelRequest,
	CreateOutputChannelResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://output/create` and returns the new channel id.
///
/// # Errors
///
/// Never returns `Err`; the `Status` type is kept for the service signature.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:CreateOutputChannelRequest,
) -> Result<Response<CreateOutputChannelResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] create_output_channel: '{}'",
		Request.name
	);

	// Sky's InstallEditorAndOutput.ts destructures { id, name }.
	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://output/create",
		json!({ "id": Request.name, "name": Request.name }),
	);

	Ok(Response::new(CreateOutputChannelResponse {
		channel_id:Request.name.clone(),
	}))
}
