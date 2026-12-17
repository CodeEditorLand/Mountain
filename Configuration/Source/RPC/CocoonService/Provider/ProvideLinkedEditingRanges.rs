//! # Mountain::RPC::CocoonService::Provider::ProvideLinkedEditingRanges
//!
//! ## What this is
//!
//! Forwards a linked-editing-ranges request to the registered provider via the
//! cancellable `ProvideLinkedEditingRanges` run.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Linked editing ranges failed: …"`; cancellation
//!   returns an empty response.
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::{DTO::Position, Registry::Trait as _};
use ::Vine::Generated::{
	ProvideLinkedEditingRangesRequest,
	ProvideLinkedEditingRangesResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideLinkedEditingRangesRequest,
) -> Result<Response<ProvideLinkedEditingRangesResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing linked editing ranges");

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = Position::Struct {
		LineNumber:Position_.map(|P| P.line).unwrap_or(0),

		Column:Position_.map(|P| P.character).unwrap_or(0),
	};

	let Forward = Service
		.environment
		.ProvideLinkedEditingRanges(DocumentURI, PositionDTO_);

	let Outcome = match Service
		.RunCancellable("ProvideLinkedEditingRanges", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideLinkedEditingRangesResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => {
			Ok(Response::new(ProvideLinkedEditingRangesResponse::default()))
		},

		Err(Error) => {
			Err(Status::internal(format!(
				"Linked editing ranges failed: {}",
				Error
			)))
		},
	}
}
