//! # Mountain::RPC::CocoonService::Provider::ProvideDocumentRangeFormatting
//!
//! ## What this is
//!
//! Forwards a document-range-formatting request to the registered provider via
//! the cancellable `ProvideDocumentRangeFormatting` run with range and fixed
//! `{tabSize: 4, insertSpaces: true}` options.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Document range formatting failed: …"`;
//!   cancellation returns an empty response.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideDocumentRangeFormattingRequest,
	ProvideDocumentRangeFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDocumentRangeFormattingRequest,
) -> Result<Response<ProvideDocumentRangeFormattingResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing document range formatting");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let R = Request.range.as_ref();

	let Range = json!({
		"StartLineNumber": R.and_then(|R| R.start.as_ref()).map(|P| P.line).unwrap_or(0),
		"StartColumn": R.and_then(|R| R.start.as_ref()).map(|P| P.character).unwrap_or(0),
		"EndLineNumber": R.and_then(|R| R.end.as_ref()).map(|P| P.line).unwrap_or(0),
		"EndColumn": R.and_then(|R| R.end.as_ref()).map(|P| P.character).unwrap_or(0),
	});

	let OptionsDTO = json!({ "tabSize": 4, "insertSpaces": true });

	let Forward = Service.environment.ProvideDocumentRangeFormattingEdits(
		DocumentURI,
		Range,
		OptionsDTO,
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
