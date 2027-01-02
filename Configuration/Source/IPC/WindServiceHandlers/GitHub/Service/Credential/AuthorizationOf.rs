//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Credential::AuthorizationOf: read one authorization context

/// Reads one authorization context, refusing a missing provider or session id.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn(
	Value: &Value,
) -> Result<AuthorizationRequest, GatewayError> {
	let ProviderID = FieldText::Fn(Value, "providerId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			GatewayError {
				Message: String::from(
					"GitHub authorization context is missing providerId",
				),

				Kind: "validation",
			}
		})?;

	let SessionID = FieldText::Fn(Value, "sessionId")
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.ok_or_else(|| {
			GatewayError {
				Message: String::from(
					"GitHub authorization context is missing sessionId",
				),

				Kind: "validation",
			}
		})?;

	let Scopes: Vec<String> = Value
		.get("scopes")
		.and_then(Value::as_array)
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Ok(AuthorizationRequest {
		ProviderID,

		SessionID,

		AccountID: FieldText::Fn(Value, "accountId").map(str::to_string),

		Scopes,

		AuthorizationServer: FieldText::Fn(Value, "authorizationServer")
			.map(str::to_string),
	})
}

use serde_json::Value;

use super::super::Argument::FieldText;
use super::{
	AuthorizationRequest::Struct as AuthorizationRequest,
	GatewayError::Struct as GatewayError,
};
