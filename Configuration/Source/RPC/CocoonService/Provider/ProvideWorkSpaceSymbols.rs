//! # Mountain::RPC::CocoonService::Provider::ProvideWorkSpaceSymbols
//!
//! ## What this is
//!
//! Forwards a workspace-symbols query to the registered provider via the
//! cancellable `ProvideWorkSpaceSymbols` run.
//!
//! ## What it refuses
//!
//! - Provider errors: `Status::internal` with `"Workspace symbols failed: …"`;
//!   cancellation returns an empty response.
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideWorkSpaceSymbolsRequest,
	ProvideWorkSpaceSymbolsResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideWorkSpaceSymbolsRequest,
) -> Result<Response<ProvideWorkSpaceSymbolsResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Providing workspace symbols for query: {}",
		Request.query
	);

	let Forward = Service.environment.ProvideWorkSpaceSymbols(Request.query);

	let Outcome = match Service
		.RunCancellable("ProvideWorkSpaceSymbols", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(Response::new(
				ProvideWorkSpaceSymbolsResponse::default(),
			));
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(ProvideWorkSpaceSymbolsResponse::default())),

		Err(Error) => {
			Connective::Internal!(Status, "Workspace symbols failed: {}", Error)
		},
	}
}
