//! # Mountain::RPC::CocoonService::Provider::ProvideInlayHints: inlay hints
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideInlayHintsRequest) ->
//!   Result<Response<ProvideInlayHintsResponse>, Status>`: runs the registered
//!   `ProvideInlayHints` provider for `uri` and the range converted to `{
//!   StartLineNumber, StartColumn, EndLineNumber, EndColumn }`, returning the
//!   default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Inlay hints
//!   failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
//! - Missing range bounds default to line and column `0`.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{ProvideInlayHintsRequest, ProvideInlayHintsResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests inlay hints for a range and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideInlayHintsRequest,
) -> Result<Response<ProvideInlayHintsResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing inlay hints");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let R = Request.range.as_ref();

	let Range = json!({
		"EndColumn": R.and_then(|R| R.end.as_ref()).map(|P| P.character).unwrap_or(0),
		"EndLineNumber": R.and_then(|R| R.end.as_ref()).map(|P| P.line).unwrap_or(0),
		"StartColumn": R.and_then(|R| R.start.as_ref()).map(|P| P.character).unwrap_or(0),
		"StartLineNumber": R.and_then(|R| R.start.as_ref()).map(|P| P.line).unwrap_or(0),
	});

	let Forward = Service.Environment.ProvideInlayHints(DocumentURI, Range);

	let Outcome = match Service
		.RunCancellable("ProvideInlayHints", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => return Ok(Response::new(ProvideInlayHintsResponse::default())),
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideInlayHintsResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Inlay hints failed: {}", Error)))
		},
	}
}
