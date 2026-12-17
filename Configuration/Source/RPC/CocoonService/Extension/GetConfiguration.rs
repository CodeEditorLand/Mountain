//! # Mountain::RPC::CocoonService::Extension::GetConfiguration
//!
//! ## What this is
//!
//! Looks up a workspace configuration value for the requesting extension:
//! composes `section.key` when both are present, otherwise falls back to
//! whichever side is non-empty, and returns the JSON-encoded value.
//!
//! ## What it refuses
//!
//! - Provider failures: logged as a warning and an empty response returned.

use CommonLibrary::Configuration::{
	DTO::{Overrides, Overrides::Struct},
	Provider::Trait as _,
};
use tonic::{Response, Status};
use ::Vine::Generated::{GetConfigurationRequest, GetConfigurationResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetConfigurationRequest,
) -> Result<Response<GetConfigurationResponse>, Status> {
	let Key = if Request.section.is_empty() {
		if Request.key.is_empty() { None } else { Some(Request.key.clone()) }
	} else if Request.key.is_empty() {
		Some(Request.section.clone())
	} else {
		Some(format!("{}.{}", Request.section, Request.key))
	};

	dev_log!("cocoon", "[CocoonService] get_configuration: key={:?}", Key);

	match Service
		.environment
		.GetConfigurationValue(Key, Overrides::Struct::default())
		.await
	{
		Ok(Value) => {
			let Bytes = M!(serde_json::to_vec(&Value) |> Default);

			Ok(Response::new(GetConfigurationResponse { value:Bytes }))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] get_configuration failed: {}",
				Error
			);

			Ok(Response::new(GetConfigurationResponse::default()))
		},
	}
}
