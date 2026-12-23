//! # LibraryMountain::RPC::CocoonService::Provider::ProvideCallHierarchyIncomingCalls: incoming calls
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
//! - `Fn(&CocoonServiceImpl, ProvideCallHierarchyRequest) ->
//!   Result<Response<ProvideCallHierarchyResponse>, Status>`: runs the
//!   registered `ProvideCallHierarchyIncomingCalls` provider with `{ name, uri
//!   }` and returns the default empty response on success.
//! - Refuses provider errors with `Status::internal` prefixed `"call hierarchy
//!   incoming failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
use serde_json::json;
use tonic::{Response, Status};
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Forwards an incoming-call request to the provider.
///
/// # Errors
///
/// Returns `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCallHierarchyRequest,
) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing call hierarchy incoming");

	let Forward =
		Service.Environment.ProvideCallHierarchyIncomingCalls(json!({
			"name": Request.item.as_ref().map(|I| I.name.as_str()).unwrap_or(""),
			"uri": Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		}));

	let Outcome = match Service
		.RunCancellable("ProvideCallHierarchyIncomingCalls", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(
				Response::new(<ProvideCallHierarchyResponse>::default()),
			);
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(<ProvideCallHierarchyResponse>::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"call hierarchy incoming failed: {}",
				Error
			)))
		},
	}
}
