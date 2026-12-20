//! # Mountain::RPC::CocoonService::Provider::ProvideOnTypeFormatting: on-type formatting
//!
//! ## Contract
//!
//! - `Fn(&CocoonServiceImpl, ProvideOnTypeFormattingRequest) ->
//!   Result<Response<ProvideOnTypeFormattingResponse>, Status>`: runs
//!   `ProvideOnTypeFormattingEdits` for `uri`, `position`, the typed
//!   `character` and fixed `{ insertSpaces: true, tabSize: 4 }` options,
//!   returning the default empty response on success.
//! - Refuses `Request` ... `uri` when `Url::parse` fails (mechanism: `Result`
//!   returning `Status::invalid_argument`).
//! - Refuses provider errors with `Status::internal` prefixed `"On-type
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
use Common::LanguageFeature::{DTO::Position, Registry::Trait as _};
use Vine::Generated::{
	ProvideOnTypeFormattingRequest,
	ProvideOnTypeFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Requests on-type formatting edits and returns an empty response.
///
/// # Errors
///
/// Returns `Status::invalid_argument` for an unparseable URI and
/// `Status::internal` when the provider run fails.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideOnTypeFormattingRequest,
) -> Result<Response<ProvideOnTypeFormattingResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing on-type formatting");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = Position::Struct {
		Column:Position_.map(|P| P.character).unwrap_or(0),

		LineNumber:Position_.map(|P| P.line).unwrap_or(0),
	};

	let OptionsDTO = json!({ "insertSpaces": true, "tabSize": 4 });

	let Forward = Service.Environment.ProvideOnTypeFormattingEdits(
		DocumentURI,
		PositionDTO_,
		Request.character,
		OptionsDTO,
	);

	let Outcome = match Service
		.RunCancellable("ProvideOnTypeFormatting", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideOnTypeFormattingResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideOnTypeFormattingResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"On-type formatting failed: {}",
				Error
			)))
		},
	}
}
