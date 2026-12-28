//! # LibraryMountain::RPC::Cocoon::CocoonService::Output::AppendOutput: append to an output channel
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
//!   `sky://output/append` with the generated `OutputAppendDTO` `{channel:
//!   Request.channel_id, value: Request.value}` and replies `Empty`.
//! - `MUST` reply `Ok(Empty)` even when the emit fails (mechanism: `let _ =`
//!   discards the emit result).
//!
//! ## Limits
//!
//! - Emission failures are logged and accounted by `IPC::SkyEmit::LogSkyEmit`
//!   but its result is discarded with `let _ =`; the caller cannot tell whether
//!   Sky received the text.
//! - Never returns `Err`.

/// Emit `sky://output/append` and reply `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:AppendOutputRequest,
) -> Result<Response<Empty>, Status> {

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://output/append",

		OutputAppendDTO { channel:Request.channel_id, value:Request.value },
	);

	Ok(Response::new(Empty {}))
}

use tonic::{Response, Status};

use Vine::Generated::{AppendOutputRequest, Empty};

use Common::Generated::Contract::CrossLanguage::OutputAppendDTO;

use crate::RPC::CocoonService::Struct;
