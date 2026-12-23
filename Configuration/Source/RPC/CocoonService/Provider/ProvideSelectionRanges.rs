//! # LibraryMountain::RPC::CocoonService::Provider::ProvideSelectionRanges: selection ranges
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
//! - `Fn(&CocoonServiceImpl, ProvideSelectionRangesRequest) ->
//!   Result<Response<ProvideSelectionRangesResponse>, Status>`: runs the
//!   registered `ProvideSelectionRanges` provider for `uri` with every position
//!   mapped to a `Position::Struct` and returns the default empty response on
//!   success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Selection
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
	ProvideSelectionRangesRequest,
	ProvideSelectionRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests selection ranges for multiple positions and returns an empty
/// response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideSelectionRangesRequest,
) -> Result<Response<ProvideSelectionRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing selection ranges");

	let Forward = Service.Environment.ProvideSelectionRanges(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
		{
			let Eliminated:Vec<Position::Struct> = Request
				.positions
				.iter()
				.map(|P| {
					Position::Struct { Column:P.character, LineNumber:P.line }
				})
				.collect();

			Eliminated
		},
	);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideSelectionRanges", Forward).await,
		Outcome,
		{
			return Ok(
				Response::new(ProvideSelectionRangesResponse::default()),
			);
		}
	));

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideSelectionRangesResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Selection ranges failed: {}", Error)))
		},
	}
}
