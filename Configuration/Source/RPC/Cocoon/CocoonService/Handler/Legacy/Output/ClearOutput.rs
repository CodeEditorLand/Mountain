//! # LibraryMountain::RPC::Cocoon::CocoonService::Output::ClearOutput: clear an output channel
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://output/clear` with `{channel: Request.channel_id}` and replies
//!   `Empty`.
//! - `MUST` reply `Ok(Empty)` even when the emit fails (mechanism: `let _ =`
//!   discards the emit result).
//!
//! ## Limits
//!
//! - Emission failures are logged and accounted by `IPC::SkyEmit::LogSkyEmit`
//!   but its result is discarded with `let _ =`; the caller cannot tell whether
//!   Sky received the clear.
//! - Never returns `Err`.

/// Emit `sky://output/clear` and reply `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:ClearOutputRequest,
) -> Result<Response<Empty>, Status> {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://output/clear",

		OutputClearDTO { channel:Request.channel_id },
	);

	Ok(Response::new(Empty {}))
}

use tonic::{Response, Status};

use Vine::Generated::{ClearOutputRequest, Empty};

use Common::Generated::Contract::CrossLanguage::OutputClearDTO;

use crate::RPC::CocoonService::Struct;
