//! # LibraryMountain::RPC::CocoonService::Provider::ProvideCodeLenses: code lenses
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
//! - `Fn(&CocoonServiceImpl, ProvideCodeLensesRequest) ->
//!   Result<Response<ProvideCodeLensesResponse>, Status>`: runs the registered
//!   `ProvideCodeLenses` provider for `uri` and returns the default empty
//!   response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Code lenses
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{ProvideCodeLensesRequest, ProvideCodeLensesResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests code lenses for the document and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCodeLensesRequest,
) -> Result<Response<ProvideCodeLensesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing code lenses");

	let Forward = Service.Environment.ProvideCodeLenses(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
	);

	let Outcome = match Service
		.RunCancellable("ProvideCodeLenses", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => return Ok(Response::new(ProvideCodeLensesResponse::default())),
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideCodeLensesResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Code lenses failed: {}", Error)))
		},
	}
}
