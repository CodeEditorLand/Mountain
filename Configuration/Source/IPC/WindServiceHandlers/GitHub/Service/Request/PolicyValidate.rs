//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::PolicyValidate: validate request options and policy against the closed upstream values

/// Validates the request `options` and `policy` fields against the upstream
/// closed values; the host has no scheduler, cache or retry, so nothing else
/// depends on them.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(Request: &Value) -> Result<(), GatewayError> {
	let Invalid =
		|Message: String| GatewayError { Message, Kind: "validation" };

	if let Some(Options) = Request.get("options").filter(|Each| !Each.is_null())
	{
		if let Some(Priority) = FieldText::Fn(Options, "priority") {
			if !Priorities::Const.contains(&Priority) {
				return Err(Invalid(String::from(
					"GitHub request priority is not a supported scheduling lane",
				)));
			}
		}
	}

	if let Some(Policy) = Request.get("policy").filter(|Each| !Each.is_null()) {
		if let Some(Retry) = Policy.get("retry") {
			if Retry != &json!(false) && !Retry.is_null() {
				return Err(Invalid(String::from(
					"GitHub request retry policy only accepts false",
				)));
			}
		}

		if let Some(Resource) =
			Policy.get("rateLimitResource").filter(|Each| !Each.is_null())
		{
			if Resource != &json!("agents:sandbox") {
				return Err(Invalid(String::from(
					"GitHub request rate-limit resource is not supported",
				)));
			}
		}
	}

	Ok(())
}

use serde_json::{Value, json};

use super::Priorities;
use super::super::{
	Argument::FieldText,
	Credential::GatewayError::Struct as GatewayError,
};
