//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CredentialsGetToken: `githubCredentials:getToken`

/// Answers the access token of one authorized GitHub session, or `null` when
/// no matching session exists.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	let Argument = Arguments.first().cloned().unwrap_or(Value::Null);

	let Request = match AuthorizationOf::Fn(&Argument) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse::Fn(&Error)),
	};

	match SessionOf::Fn(&Request, Environment).await {
		Ok(Some(Session)) => {
			Ok(json!([
				{ "type": "success", "value": Session.AccessToken },

				null
			]))
		},

		Ok(None) => Ok(json!([{ "type": "success", "value": null }, null])),

		Err(Error) => Ok(ErrorResponse::Fn(&Error)),
	}
}

use serde_json::{Value, json};

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::Service::{
	Credential::{AuthorizationOf, SessionOf},
	Response::ErrorResponse,
};
