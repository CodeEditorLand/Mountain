//! # LibraryMountain::RPC::CocoonService::Provider::ProvideDocumentRangeFormatting: range formatting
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
//! - `Fn(&CocoonServiceImpl, ProvideDocumentRangeFormattingRequest) ->
//!   Result<Response<ProvideDocumentRangeFormattingResponse>, Status>`: runs
//!   `ProvideDocumentRangeFormattingEdits` for `uri`, the request range and
//!   fixed `{ insertSpaces: true, tabSize: 4 }` options, returning the default
//!   empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Document range
//!   formatting failed: "` (mechanism: `match` on the outcome).
//!
//! ## Limits
//!
//! - The provider result is discarded; cancellation and success both return the
//!   default empty response.
//! - Formatting options are fixed and ignore any client-provided options.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use Common::LanguageFeature::Registry::Trait as _;
use Vine::Generated::{
	ProvideDocumentRangeFormattingRequest,
	ProvideDocumentRangeFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests range-formatting edits and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDocumentRangeFormattingRequest,
) -> Result<Response<ProvideDocumentRangeFormattingResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing document range formatting");

	let R = Request.range.as_ref();

	let Forward = Service.Environment.ProvideDocumentRangeFormattingEdits(
		Url::parse(
		Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	)
	.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,

		json!({
		"EndColumn": R.and_then(|R| R.end.as_ref()).map(|P| P.character).unwrap_or(0),
		"EndLineNumber": R.and_then(|R| R.end.as_ref()).map(|P| P.line).unwrap_or(0),
		"StartColumn": R.and_then(|R| R.start.as_ref()).map(|P| P.character).unwrap_or(0),
		"StartLineNumber": R.and_then(|R| R.start.as_ref()).map(|P| P.line).unwrap_or(0),
	}),

		json!({ "insertSpaces": true, "tabSize": 4 }),
	);

	let Outcome = match Service
		.RunCancellable("ProvideDocumentRangeFormatting", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideDocumentRangeFormattingResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideDocumentRangeFormattingResponse::default()))
		},

		Err(Error) => {
			Err(Status::internal(format!(
				"Document range formatting failed: {}",
				Error
			)))
		},
	}
}
