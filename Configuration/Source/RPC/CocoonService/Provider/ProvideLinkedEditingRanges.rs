//! # LibraryMountain::RPC::CocoonService::Provider::ProvideLinkedEditingRanges: linked editing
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
//! - `Fn(&CocoonServiceImpl, ProvideLinkedEditingRangesRequest) ->
//!   Result<Response<ProvideLinkedEditingRangesResponse>, Status>`: runs the
//!   registered `ProvideLinkedEditingRanges` provider at `uri`/`position` and
//!   returns the default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Linked editing
//!   ranges failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::{DTO::Position, Registry::Trait as _};
use Vine::Generated::{
	ProvideLinkedEditingRangesRequest,
	ProvideLinkedEditingRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests linked-editing ranges at a position and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideLinkedEditingRangesRequest,
) -> Result<Response<ProvideLinkedEditingRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing linked editing ranges");

	let Position_ = Request.position.as_ref();

	let Forward = Service.Environment.ProvideLinkedEditingRanges(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
		Position::Struct {
			Column:Position_.map(|P| P.character).unwrap_or(0),

			LineNumber:Position_.map(|P| P.line).unwrap_or(0),
		},
	);

	let Outcome = match Service
		.RunCancellable("ProvideLinkedEditingRanges", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideLinkedEditingRangesResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideLinkedEditingRangesResponse::default()))
		},

		Err(Error) => {
			Err(Status::internal(format!(
				"Linked editing ranges failed: {}",
				Error
			)))
		},
	}
}
