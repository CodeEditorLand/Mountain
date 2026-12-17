//! # Mountain::RPC::CocoonService::Provider::ProvideSelectionRanges
//!
//! ## What this is
//!
//! Forwards a selection-ranges request (multiple positions per call) to the
//! registered provider via the cancellable `ProvideSelectionRanges` run,
//! mapping protobuf positions to `Position::Struct`.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Selection ranges failed: …"`; cancellation returns
//!   an empty response.
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::{DTO::Position, Registry::Trait as _};
use ::Vine::Generated::{
	ProvideSelectionRangesRequest,
	ProvideSelectionRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideSelectionRangesRequest,
) -> Result<Response<ProvideSelectionRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing selection ranges");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let PositionDTOS:Vec<Position::Struct> = Request
		.positions
		.iter()
		.map(|P| Position::Struct { LineNumber:P.line, Column:P.character })
		.collect();

	let Forward =
		Service.environment.ProvideSelectionRanges(DocumentURI, PositionDTOS);

	let Outcome =
		match Service.RunCancellable("ProvideSelectionRanges", Forward).await {
			Some(Outcome) => Outcome,

			None => {
				return Ok(Response::new(
					ProvideSelectionRangesResponse::default(),
				));
			},
		};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideSelectionRangesResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Selection ranges failed: {}", Error)))
		},
	}
}
