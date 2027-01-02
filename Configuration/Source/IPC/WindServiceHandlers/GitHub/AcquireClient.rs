//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::AcquireClient: `github:acquireClient`

/// Resolves the caller's authorization through the authentication owner and
/// registers one account GitHub client lease.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	let ClientID = ClientIDOf::Fn(Arguments, "github:acquireClient")?;

	let Authorization = Arguments
		.first()
		.and_then(|Each| Each.get("authorization"))
		.cloned()
		.unwrap_or(Value::Null);

	{
		let Guard = Locked::Fn();

		if Guard.Leases.contains_key(&ClientID) {
			return Err(String::from("GitHub client lease already exists"));
		}
	}

	let Request = match AuthorizationOf::Fn(&Authorization) {
		Ok(Request) => Request,

		Err(Error) => return Ok(ErrorResponse::Fn(&Error)),
	};

	match ResolveAuthorization::Fn(&Request, Environment).await {
		Ok(Client) => {
			{
				let mut Guard = Locked::Fn();

				Guard.Leases.insert(
					ClientID,
					Lease {
						Authorization: Some(Client.Authorization.clone()),

						Token: Client.Token,

						ApiBaseUri: Client.ApiBaseUri,

						GraphQlUri: Client.GraphQlUri,

						RawBaseUri: Client.RawBaseUri,
					},
				);
			}

			Ok(json!([
				{ "type": "success", "value": Client.Authorization },

				null
			]))
		},

		Err(Error) => Ok(ErrorResponse::Fn(&Error)),
	}
}

use serde_json::{Value, json};

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::Service::{
	Argument::ClientIDOf,
	Credential::{AuthorizationOf, ResolveAuthorization},
	Response::ErrorResponse,
	Table::{Lease::Struct as Lease, Locked},
};
