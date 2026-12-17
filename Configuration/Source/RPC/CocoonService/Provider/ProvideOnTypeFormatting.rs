//! # Mountain::RPC::CocoonService::Provider::ProvideOnTypeFormatting
//!
//! ## What this is
//!
//! Forwards an on-type-formatting request to the registered provider via the
//! cancellable `ProvideOnTypeFormatting` run with the typed character and fixed
//! `{tabSize: 4, insertSpaces: true}` options.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"On-type formatting failed: …"`; cancellation
//!   returns an empty response.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::{DTO::Position, Registry::Trait as _};
use ::Vine::Generated::{
	ProvideOnTypeFormattingRequest,
	ProvideOnTypeFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
		LineNumber:Position_.map(|P| P.line).unwrap_or(0),

		Column:Position_.map(|P| P.character).unwrap_or(0),
	};

	let OptionsDTO = json!({ "tabSize": 4, "insertSpaces": true });

	let Forward = Service.environment.ProvideOnTypeFormattingEdits(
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
