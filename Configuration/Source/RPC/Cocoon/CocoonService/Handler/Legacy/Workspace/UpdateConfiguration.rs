//! # LibraryMountain::RPC::Cocoon::CocoonService::Workspace::UpdateConfiguration: configuration change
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
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: emits one
//!   `sky://configuration/changed` with the same `{ keys }` payload shape the
//!   provider write path uses, and returns an empty response.
//! - `MUST NOT` fail on an emission error: the `emit` result is discarded with
//!   `let _ =`.
//!
//! ## Limits
//!
//! - Does not guarantee the workbench refreshed: emission errors are logged and
//!   accounted by `IPC::SkyEmit::LogSkyEmit` but its result is discarded with
//!   `let _ =`.
//! - Does not carry setting values, only the changed key names. The provider
//!   path emits the same shape for its own writes; this RPC handler is the
//!   single emitter for the Cocoon-originated update path and does not send a
//!   second legacy `configuration.change`.

/// Emits one `sky://configuration/changed` with the changed key names under
/// the canonical `keys` field.
pub async fn Fn(
	Service:&Struct,

	Request:UpdateConfigurationRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] update_configuration: {} changed keys",

		Request.changed_keys.len()
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://configuration/changed",

		json!({ "keys": Request.changed_keys }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, UpdateConfigurationRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
