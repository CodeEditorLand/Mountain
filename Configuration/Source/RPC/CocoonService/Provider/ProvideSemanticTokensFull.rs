//! # Mountain::RPC::CocoonService::Provider::ProvideSemanticTokensFull: semantic tokens
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideSemanticTokensRequest) ->
//!   Result<Response<ProvideSemanticTokensResponse>, Status>`: runs the
//!   registered `ProvideSemanticTokensFull` provider for `uri` and returns the
//!   default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Semantic tokens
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
	ProvideSemanticTokensRequest,
	ProvideSemanticTokensResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests full semantic tokens and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideSemanticTokensRequest,
) -> Result<Response<ProvideSemanticTokensResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing semantic tokens");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Forward = Service.Environment.ProvideSemanticTokensFull(DocumentURI);

	let Outcome = match Service
		.RunCancellable("ProvideSemanticTokensFull", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideSemanticTokensResponse::default()));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideSemanticTokensResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Semantic tokens failed: {}", Error)))
		},
	}
}
