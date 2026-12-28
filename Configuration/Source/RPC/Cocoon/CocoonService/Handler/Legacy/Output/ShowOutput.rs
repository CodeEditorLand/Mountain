//! # LibraryMountain::RPC::Cocoon::CocoonService::Output::ShowOutput: output channel display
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
//! - `Fn(&Struct, ShowOutputRequest) -> Result<Response<Empty>, Status>`: emits
//!   `sky://output/show` with `{ channel: Request.channel_id }` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failure: the emit goes through
//!   `IPC::SkyEmit::LogSkyEmit`, which logs the outcome and counts it with a
//!   bounded failed-emit gap under `ReactorBestEffort`; its result is discarded
//!   with `let _ =` and `Ok` is always returned.

/// Emits `sky://output/show` for the requested channel and returns `Empty`.
///
/// # Errors
///
/// Never returns `Err`; the `Status` type is kept for the service signature.
pub async fn Fn(
	Service:&Struct,

	Request:ShowOutputRequest,
) -> Result<Response<Empty>, Status> {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://output/show",

		OutputShowDTO {
			channel:Request.channel_id,
			preserve_focus:None,
			visible:None,
		},
	);

	Ok(Response::new(Empty {}))
}

use tonic::{Response, Status};

use Vine::Generated::{Empty, ShowOutputRequest};

use Common::Generated::Contract::CrossLanguage::OutputShowDTO;

use crate::RPC::CocoonService::Struct;
