//! # Providers::AsExternalURI::Resolution::Fn: resolve the request URI
//!
//! ## Contract
//!
//! - `Fn(RequestID, Params, Environment) -> Response<GenericResponse>`: renders
//!   the request URI, parses it (falling back to `file:///`), resolves it
//!   through `Resolution::ResolveWithTunnel::Fn`, and returns
//!   `Resolution::Components::Fn(&Resolved)` or `FileSystem::Err::Fn(-32000,
//!   "asExternalUri: <reason>")`.

/// Resolves the request URI against tunnel/remote state (opening a tunnel on
/// demand when the provider is active) and returns its components.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let URIStr = super::URITextOf::Fn(&Params);

	let Parsed = match URIStr.parse::<Url>().or_else(|_| Url::parse("file:///"))

	{
		Ok(Parsed) => Parsed,

		Err(Why) => {
			return FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("asExternalUri: {}", Why),
			);
		},
	};

	match super::ResolveWithTunnel::Fn(&Parsed, Environment).await {
		Ok(Resolved) => {
			FileSystem::Ok::Fn(RequestID, &super::Components::Fn(&Resolved))
		},

		Err(Reason) => {
			FileSystem::Err::Fn(
				RequestID,

				-32000,

				format!("asExternalUri: {}", Reason),
			)
		},
	}
}

use serde_json::Value;

use tonic::Response;

use url::Url;

use Vine::Generated::GenericResponse;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	RPC::CocoonService::Protocol::GenericRequest::FileSystem,
};
