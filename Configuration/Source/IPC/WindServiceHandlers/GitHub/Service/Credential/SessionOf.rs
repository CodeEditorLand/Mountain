//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::SessionOf: look up the authorized session in the existing authentication owner

/// Looks up the authorized session in the existing authentication owner.
pub(in crate::IPC::WindServiceHandlers::GitHub) async fn Fn(
	Request: &AuthorizationRequest,

	Environment: &MountainEnvironment,
) -> Result<Option<Common::Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>, GatewayError> {
	let Sessions = Environment
		.GetSessions(
			Request.ProviderID.clone(),
			Request.Scopes.clone(),
			Some(json!({ "silent": true })),
		)
		.await
		.map_err(|Error| {
			GatewayError {
				Message: format!("GitHub session lookup failed: {Error}"),

				Kind: "authentication",
			}
		})?;

	Ok(Sessions.into_iter().find(|Each| Each.ID == Request.SessionID))
}

use serde_json::json;
use Common::Authentication::ContractAuthentication as _;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::{
	AuthorizationRequest::Struct as AuthorizationRequest,
	GatewayError::Struct as GatewayError,
};
