//! # Mountain::RPC::CocoonService::Provider::ProvideFoldingRanges
//!
//! ## What this is
//!
//! Forwards a folding-ranges request to the registered provider via the
//! cancellable `ProvideFoldingRanges` run.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Folding ranges failed: …"`; cancellation returns
//!   an empty response.
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideFoldingRangesRequest,
	ProvideFoldingRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideFoldingRangesRequest,
) -> Result<Response<ProvideFoldingRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing folding ranges");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Forward = Service.environment.ProvideFoldingRanges(DocumentURI);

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
