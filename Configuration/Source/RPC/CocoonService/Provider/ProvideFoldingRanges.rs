//! # Mountain::RPC::CocoonService::Provider::ProvideFoldingRanges: folding ranges
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideFoldingRangesRequest) ->
//!   Result<Response<ProvideFoldingRangesResponse>, Status>`: runs the
//!   registered `ProvideFoldingRanges` provider for `uri` and returns the
//!   default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Folding ranges
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	ProvideFoldingRangesRequest,
	ProvideFoldingRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests folding ranges for the document and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideFoldingRangesRequest,
) -> Result<Response<ProvideFoldingRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing folding ranges");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Forward = Service.Environment.ProvideFoldingRanges(DocumentURI);

	let Outcome = match Service
		.RunCancellable("ProvideFoldingRanges", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideFoldingRangesResponse::default()));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideFoldingRangesResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Folding ranges failed: {}", Error)))
		},
	}
}
