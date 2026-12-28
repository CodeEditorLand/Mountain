//! # LibraryMountain::RPC::Cocoon::CocoonService::Output::CreateOutputChannel: output channel creation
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
//! - `Fn(&Struct, CreateOutputChannelRequest) ->
//!   Result<Response<CreateOutputChannelResponse>, Status>`: emits
//!   `sky://output/create` with `{ id, name }` both set to `Request.name` and
//!   returns `channel_id` equal to `Request.name`.
//! - `MUST` send `{ id, name }` rather than `{ channel }` so Sky can key its
//!   output map.
//!
//! ## Limits
//!
//! - Does not report emission failure: the emit goes through
//!   `IPC::SkyEmit::LogSkyEmit`, which logs the outcome and counts it with a
//!   bounded failed-emit gap under `ReactorBestEffort`; its result is discarded
//!   with `let _ =` and `Ok` is always returned.
//!
//! Because: Sky's `InstallEditorAndOutput.ts` destructures `{ id, name }`.

/// Emits `sky://output/create` and returns the new channel id.
///
/// # Errors
///
/// Never returns `Err`; the `Status` type is kept for the service signature.
pub async fn Fn(
	Service:&Struct,

	Request:CreateOutputChannelRequest,
) -> Result<Response<CreateOutputChannelResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] create_output_channel: '{}'",

		Request.name
	);

	// Sky's InstallEditorAndOutput.ts destructures { id, name }.
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://output/create",

		OutputCreateDTO { id:Request.name.clone(), name:Request.name.clone() },
	);

	Ok(Response::new(CreateOutputChannelResponse {
		channel_id:Request.name.clone(),
	}))
}

use tonic::{Response, Status};

use Vine::Generated::{
	CreateOutputChannelRequest,
	CreateOutputChannelResponse,
};

use Common::Generated::Contract::CrossLanguage::OutputCreateDTO;

use crate::{RPC::CocoonService::Struct, dev_log};
