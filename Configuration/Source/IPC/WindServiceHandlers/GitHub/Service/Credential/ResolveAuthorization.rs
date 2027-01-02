//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::ResolveAuthorization: resolve one authorization context into a client lease credential

/// Resolves one authorization context into a client lease credential.
pub(in crate::IPC::WindServiceHandlers::GitHub) async fn Fn(
	Request: &AuthorizationRequest,

	Environment: &MountainEnvironment,
) -> Result<GatewayClient, GatewayError> {
	let Some(Session) = SessionOf::Fn(Request, Environment).await? else {
		return Err(GatewayError {
			Message: String::from("GitHub session is not available"),

			Kind: "authentication",
		});
	};

	if let Some(AccountID) = &Request.AccountID {
		if &Session.Account.ID != AccountID {
			return Err(GatewayError {
				Message: String::from(
					"GitHub credential callback returned a different grant",
				),

				Kind: "authentication",
			});
		}
	}

	if !ScopesMatch::Fn(&Session.Scopes, &Request.Scopes)
		|| Session.AccessToken.is_empty()
	{
		return Err(GatewayError {
			Message: String::from(
				"GitHub credential callback returned a different grant",
			),

			Kind: "authentication",
		});
	}

	let (ApiBase, GraphQl, RawBase) =
		DeriveEndpoints::Fn(Request.AuthorizationServer.as_deref())?;

	let ApiBaseUri = NormalizeReadApiBase::Fn(&ApiBase)?;

	let GraphQlUri = NormalizeReadApiBase::Fn(&GraphQl)?;

	let ApiUrl = Url::parse(&ApiBaseUri).map_err(|_| {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
	})?;

	let GraphUrl = Url::parse(&GraphQlUri).map_err(|_| {
		GatewayError {
			Message: String::from("Invalid GitHub read API endpoint"),

			Kind: "validation",
		}
	})?;

	if ApiUrl.scheme() != GraphUrl.scheme()
		|| ApiUrl.host_str() != GraphUrl.host_str()
		|| ApiUrl.port_or_known_default() != GraphUrl.port_or_known_default()
	{
		return Err(GatewayError {
			Message: String::from(
				"GitHub credential callback returned mismatched endpoints",
			),

			Kind: "validation",
		});
	}

	let mut Authorization = json!({
		"accountId": Session.Account.ID,
		"providerId": Request.ProviderID,
		"scopes": Request.Scopes,
		"sessionId": Request.SessionID,
	});

	if let Some(Server) = &Request.AuthorizationServer {
		if let Value::Object(Object) = &mut Authorization {
			Object.insert(String::from("authorizationServer"), json!(Server));
		}
	}

	Ok(GatewayClient {
		Authorization,

		Token: Session.AccessToken,

		ApiBaseUri,

		GraphQlUri,

		RawBaseUri: RawBase,
	})
}

use serde_json::{Value, json};
use url::Url;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::{
	AuthorizationRequest::Struct as AuthorizationRequest,
	DeriveEndpoints,
	GatewayClient::Struct as GatewayClient,
	GatewayError::Struct as GatewayError,
	NormalizeReadApiBase,
	ScopesMatch,
	SessionOf,
};
