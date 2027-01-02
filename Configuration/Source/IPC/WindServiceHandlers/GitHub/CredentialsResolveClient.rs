//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CredentialsResolveClient: `githubCredentials:resolveClient`

/// Resolves one GitHub authorization context into client endpoints and grant.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf::Fn(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse::Fn(&Error)),
	};

	match ResolveAuthorization::Fn(&Request, Environment).await {
		Ok(Client) => {
			Ok(json!([
				{
					"type": "success",
					"value": {
						"apiBaseUri": Client.ApiBaseUri,
						"authorization": Client.Authorization,
						"graphQlUri": Client.GraphQlUri,
					},
				},

				null
			]))
		},

		Err(Error) => Ok(ErrorResponse::Fn(&Error)),
	}
}

use serde_json::{Value, json};

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::Service::{
	Credential::{AuthorizationOf, ResolveAuthorization},
	Response::ErrorResponse,
};
