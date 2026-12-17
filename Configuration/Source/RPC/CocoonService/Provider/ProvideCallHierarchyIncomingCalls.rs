//! # Mountain::RPC::CocoonService::Provider::ProvideCallHierarchyIncomingCalls
//!
//! ## What this is
//!
//! Forwards a call-hierarchy incoming request to the registered provider via
//! the cancellable `ProvideCallHierarchyIncomingCalls` run with `{name, uri}`.
//!
//! ## What it refuses
//!
//! - Provider errors: `Status::internal` with `"call hierarchy incoming failed:
//!   …"`; cancellation returns an empty response.
use serde_json::json;
use tonic::{Response, Status};
use CommonLibrary::LanguageFeature::Registry::Trait as _;
use ::Vine::Generated::{
	ProvideCallHierarchyRequest,
	ProvideCallHierarchyResponse,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ProvideCallHierarchyRequest,
) -> Result<Response<ProvideCallHierarchyResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] Providing call hierarchy incoming");

	let ItemDTO = json!({
		"name": Request.item.as_ref().map(|I| I.name.as_str()).unwrap_or(""),
		"uri": Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	});

	let Forward =
		Service.environment.ProvideCallHierarchyIncomingCalls(ItemDTO);

	let Outcome = match Service
		.RunCancellable("ProvideCallHierarchyIncomingCalls", Forward)
		.await
	{
		Some(Outcome) => Outcome,

		None => {
			return Ok(
				Response::new(<ProvideCallHierarchyResponse>::default()),
			);
		},
	};

	match Outcome {
		Ok(_) => Ok(Response::new(<ProvideCallHierarchyResponse>::default())),

		Err(Error) => {
			Err(Status::internal(format!(
				"call hierarchy incoming failed: {}",
				Error
			)))
		},
	}
}
