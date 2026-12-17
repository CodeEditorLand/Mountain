//! # Mountain::RPC::CocoonService::Provider::ProvideRenameEdits
//!
//! ## What this is
//!
//! Forwards a rename-edits request to the registered provider via the
//! cancellable `ProvideRenameEdits` run with position and new name.
//!
//! ## What it refuses
//!
//! - Invalid URI: `Status::invalid_argument`; provider errors:
//!   `Status::internal` with `"Rename edits failed: …"`; cancellation returns
//!   an empty response.
use tonic::{Response, Status};
use url::Url;
use CommonLibrary::LanguageFeature::{DTO::Position, Registry::Trait as _};
use ::Vine::Generated::{
	ProvideRenameEditsRequest,
	ProvideRenameEditsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideRenameEditsRequest,
) -> Result<Response<ProvideRenameEditsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing rename edits: new_name={}",
		Request.new_name
	);

	let URI = Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or("");

	let DocumentURI = Url::parse(URI)
		.map_err(|E| Status::invalid_argument(format!("Invalid URI: {}", E)))?;

	let Position_ = Request.position.as_ref();

	let PositionDTO_ = Position::Struct {
		LineNumber:Position_.map(|P| P.line).unwrap_or(0),

		Column:Position_.map(|P| P.character).unwrap_or(0),
	};

	let Forward = Service.environment.ProvideRenameEdits(
		DocumentURI,
		PositionDTO_,
		Request.new_name,
	);

	let Outcome = match Service
		.RunCancellable("ProvideRenameEdits", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(ProvideRenameEditsResponse::default()));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideRenameEditsResponse::default())),

		Err(Error) => {
			Err(Status::internal(format!("Rename edits failed: {}", Error)))
		},
	}
}
