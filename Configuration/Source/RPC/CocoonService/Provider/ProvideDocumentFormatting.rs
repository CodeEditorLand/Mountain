//! # LibraryMountain::RPC::CocoonService::Provider::ProvideDocumentFormatting: document formatting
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
//! - `Fn(&CocoonServiceImpl, ProvideDocumentFormattingRequest) ->
//!   Result<Response<ProvideDocumentFormattingResponse>, Status>`: runs
//!   `ProvideDocumentFormattingEdits` for `uri` with fixed `{ insertSpaces:
//!   true, tabSize: 4 }` options and returns the default empty response on
//!   success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"Document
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
	ProvideDocumentFormattingRequest,
	ProvideDocumentFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests document-formatting edits and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDocumentFormattingRequest,
) -> Result<Response<ProvideDocumentFormattingResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing document formatting");

	let Forward = Service.Environment.ProvideDocumentFormattingEdits(
		Url::parse(
			Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
		)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?,
		json!({ "insertSpaces": true, "tabSize": 4 }),
	);

	let Outcome = match Service
		.RunCancellable("ProvideDocumentFormatting", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideDocumentFormattingResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideDocumentFormattingResponse::default()))
		},

		Err(Error) => {
			Err(Status::internal(format!(
				"Document formatting failed: {}",
				Error
			)))
		},
	}
}
