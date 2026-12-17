//! # Mountain::RPC::CocoonService::Provider::ProvideTypeHierarchySubtypes
//!
//! ## What this is
//!
//! Forwards a type-hierarchy subtypes request to the registered provider via
//! the cancellable `ProvideTypeHierarchySubtypes` run with `{name, uri}`.
//!
//! ## What it refuses
//!
//! - Provider errors: `Status::internal` with `"type hierarchy subtypes failed:
//!   …"`; cancellation returns an empty response.
use serde_json::json;
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideTypeHierarchyRequest,
	ProvideTypeHierarchyResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideTypeHierarchyRequest,
) -> Result<Response<ProvideTypeHierarchyResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing type hierarchy subtypes");

	let ItemDTO = json!({
		"name": Request.item.as_ref().map(|I| I.name.as_str()).unwrap_or(""),
		"uri": Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	});

	let Forward = Service.environment.ProvideTypeHierarchySubtypes(ItemDTO);

	let Outcome = match Service
		.RunCancellable("ProvideTypeHierarchySubtypes", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(
				Response::new(<ProvideTypeHierarchyResponse>::default()),
			);
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(<ProvideTypeHierarchyResponse>::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"type hierarchy subtypes failed: {}",
				Error
			)))
		},
	}
}
