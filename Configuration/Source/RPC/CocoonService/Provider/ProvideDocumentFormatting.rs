//! # Mountain::RPC::CocoonService::Provider::ProvideDocumentFormatting
//!
//! ## What this is
//!
//! Forwards a document-formatting request to the registered provider via the
//! cancellable `ProvideDocumentFormatting` run with fixed `{tabSize: 4,
//! insertSpaces: true}` options.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Document formatting failed: …"`; cancellation
//!   returns an empty response.
use serde_json::json;
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideDocumentFormattingRequest,
	ProvideDocumentFormattingResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideDocumentFormattingRequest,
) -> Result<Response<ProvideDocumentFormattingResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing document formatting");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let OptionsDTO = json!({ "tabSize": 4, "insertSpaces": true });

	let Forward = Service
		.environment
		.ProvideDocumentFormattingEdits(DocumentURI, OptionsDTO);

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
