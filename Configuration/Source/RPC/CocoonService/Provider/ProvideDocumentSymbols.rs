//! # LibraryMountain::RPC::CocoonService::Provider::ProvideDocumentSymbols: document symbols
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
//! - `Fn(&CocoonServiceImpl, ProvideDocumentSymbolsRequest) ->
//!   Result<Response<ProvideDocumentSymbolsResponse>, Status>`: runs the
//!   registered `ProvideDocumentSymbols` provider for `uri` and returns the
//!   default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Document
//!   symbols failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	ProvideDocumentSymbolsRequest,
	ProvideDocumentSymbolsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests document symbols and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDocumentSymbolsRequest,
) -> Result<Response<ProvideDocumentSymbolsResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing document symbols");

	let Forward = Service.Environment.ProvideDocumentSymbols(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
	);

	let Outcome = M!(Take_Some_Or(
		Service.RunCancellable("ProvideDocumentSymbols", Forward).await,
		Outcome,
		{
			return Ok(
				Response::new(ProvideDocumentSymbolsResponse::default()),
			);
		}
	));

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideDocumentSymbolsResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Document symbols failed: {}", Error)))
		},
	}
}
