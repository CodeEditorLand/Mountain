//! # Mountain::RPC::CocoonService::Provider::ProvideCallHierarchyOutgoingCalls: outgoing calls
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideCallHierarchyRequest) ->
//!   Result<Response<ProvideCallHierarchyResponse>, Status>`: runs the
//!   registered `ProvideCallHierarchyOutgoingCalls` provider with `{ name, uri
//!   }` and returns the default empty response on success.
//! - Refuses provider errors with `Status::internal` prefixed `"call hierarchy
//!   outgoing failed: "` (mechanism: `match` on the outcome).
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

/// Forwards an outgoing-call request to the provider.
///
/// # Errors
///
/// Returns `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCallHierarchyRequest,
) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing call hierarchy outgoing");

	let ItemDTO = json!({
		"name": Request.item.as_ref().map(|I| I.name.as_str()).unwrap_or(""),
		"uri": Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	});

	let Forward =
		Service.Environment.ProvideCallHierarchyOutgoingCalls(ItemDTO);

	let Outcome = match Service
		.RunCancellable("ProvideCallHierarchyOutgoingCalls", Forward)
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
				"call hierarchy outgoing failed: {}",
				Error
			)))
		},
	}
}
