//! # Mountain::RPC::CocoonService::Provider::ProvideCallHierarchyOutgoingCalls
//!
//! ## What this is
//!
//! Forwards a call-hierarchy outgoing request to the registered provider via
//! the cancellable `ProvideCallHierarchyOutgoingCalls` run with `{name, uri}`.
//!
//! ## What it refuses
//!
//! - Provider errors: `Status::internal` with `"call hierarchy outgoing failed:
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
	dev_log!("cocoon", "[CocoonService] Providing call hierarchy outgoing");

	let ItemDTO = json!({
		"name": Request.item.as_ref().map(|I| I.name.as_str()).unwrap_or(""),
		"uri": Request.uri.as_ref().map(|U| U.value.as_str()).unwrap_or(""),
	});

	let Forward =
		Service.environment.ProvideCallHierarchyOutgoingCalls(ItemDTO);

	let Outcome = match Service
		.RunCancellable("ProvideCallHierarchyOutgoingCalls", Forward)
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
				"call hierarchy outgoing failed: {}",
				Error
			)))
		},
	}
}
