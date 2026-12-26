//! # LibraryMountain::RPC::Cocoon::CocoonService::SCM::UpdateSCMGroup: SCM group resource-state handler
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
//!   `sky://scm/updateGroup` with `{groupId, providerId, resourceStates,
//!   scmId}` where `scmId` is `Request.provider_id` and each resource state is
//!   `{decorations, uri}` (`uri` empty when absent), then replies `Empty`.
//! - Refuses nothing: emission errors are ignored (mechanism: `let _ =`) and
//!   `Empty` is returned.
//!
//! ## Limits
//!
//! - Does not carry group label or metadata; `update_scm_group` only carries
//!   resource states.
//! - Does not report emission failure to the caller.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits a `sky://scm/updateGroup` event with the request's resource states
/// and replies `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:UpdateScmGroupRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] update_scm_group: provider={} group={}",
		Request.provider_id,
		Request.group_id
	);

	let ResourceStates:Vec<serde_json::Value> = Request
		.resource_states
		.iter()
		.map(|RS| {
			json!({
				"decorations": RS.decorations,
				"uri": RS.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
			})
		})
		.collect();

	// update_scm_group carries resource states, not group metadata.
	// Emit to Sky through the logged wrapper so the SCM panel shows changed
	// files.
	// scmID + providerID both set so Sky's ResolveSCMShim finds the shim.
	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,
		"sky://scm/updateGroup",
		json!({
			"groupId": Request.group_id,
			"providerId": Request.provider_id,
			"resourceStates": ResourceStates,
			"scmId": Request.provider_id,
		}),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;
use tonic::{Response, Status};
use Vine::Generated::{Empty, UpdateScmGroupRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
