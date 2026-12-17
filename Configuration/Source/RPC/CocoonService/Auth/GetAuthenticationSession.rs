//! # Mountain::RPC::CocoonService::Auth::GetAuthenticationSession
//!
//! ## What this is
//!
//! Returns an authentication session for the requested provider: finds a
//! registered `Authentication` provider whose selector encodes `provider_id`,
//! forwards `[providerID, scopes, {createIfNone, clearSessionPreference,
//! forceNewSession}]` to Cocoon `ExtHostAuthentication$getSession` (10 s
//! timeout) and maps `{id, accessToken, account{label,id}, scopes}` back to
//! proto.
//!
//! ## What it refuses
//!
//! - No registered provider, a `null` reply or a Cocoon error: the default
//!   empty response ("no session available").
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use serde_json::json;
use tonic::{Response, Status};
use ::Vine::Generated::{
	GetAuthenticationSessionRequest,
	GetAuthenticationSessionResponse,
};

use crate::{
	RPC::CocoonService::CocoonServiceImpl,
	Vine::Client::SendRequest,
	dev_log,
};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:GetAuthenticationSessionRequest,
) -> Result<Response<GetAuthenticationSessionResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] get_authentication_session: provider={}",
		Request.provider_id
	);

	// Look up a registered authentication provider whose Selector encodes the
	// requested provider_id (stored as `[{"provider": "<id>"}]` by
	// RegisterAuthenticationProvider). Iterate all registered providers rather
	// than reconstructing the hash so the lookup is hash-algorithm-independent.
	let ProviderFound = Service
		.environment
		.ApplicationState
		.Extension
		.ProviderRegistration
		.GetProviders()
		.into_values()
		.any(|dto| {
			if dto.ProviderType != ProviderType::Enum::Authentication {
				return false;
			}

			// Selector shape: [{"provider": "<id>"}]
			M!(dto.Selector
				|> Key(0)
				|> Child("provider")
				|> Texted
				|> Map(|id| id == Request.provider_id)
				|> Default)
		});

	match ProviderFound {
		true => {},

		false => {
			dev_log!(
				"cocoon",
				"[CocoonService] get_authentication_session: no provider \
				 registered for '{}'",
				Request.provider_id
			);

			return Ok(Response::new(
				GetAuthenticationSessionResponse::default(),
			));
		},
	}

	// Forward to Cocoon's ExtHostAuthentication$getSession. Payload mirrors the
	// VS Code extension-host wire format: [providerID, scopes, options].
	let Payload = json!([
		Request.provider_id,

		Request.scopes,

		{
			"createIfNone": Request.create_if_none,
			"clearSessionPreference": Request.clear_session_preference,
			"forceNewSession": false,
		}
	]);

	match SendRequest::Fn(
		"cocoon-main",
		"ExtHostAuthentication$getSession".to_string(),
		Payload,
		10000,
	)
	.await
	{
		Ok(Session) if !Session.is_null() => {
			let id = M!(Session |> Key("id") |> Texted |> Or("") |> Genic);

			let access_token =
				M!(Session |> Key("accessToken") |> Texted |> Or("") |> Genic);

			let account_label = M!(Session
				|> Key("account")
				|> Child("label")
				|> Texted
				|> Default)
			.to_string();

			let account_id = M!(Session
				|> Key("account")
				|> Child("id")
				|> Texted
				|> Default)
			.to_string();

			let scopes = M!(Session
				|> Key("scopes")
				|> Listed
				|> Map(|arr| {
					arr.iter()
						.filter_map(|s| s.as_str())
						.map(|s| s.to_string())
						.collect::<Vec<String>>()
				})
				|> Default);

			dev_log!(
				"cocoon",
				"[CocoonService] get_authentication_session: session id='{}' \
				 for provider='{}'",
				id,
				Request.provider_id
			);

			Ok(Response::new(GetAuthenticationSessionResponse {
				id,
				access_token,
				account_label,
				account_id,
				scopes,
			}))
		},

		Ok(_) => {
			// Cocoon returned null - provider active but no session available.
			dev_log!(
				"cocoon",
				"[CocoonService] get_authentication_session: provider='{}' \
				 returned no session",
				Request.provider_id
			);

			Ok(Response::new(GetAuthenticationSessionResponse::default()))
		},

		Err(Error) => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] get_authentication_session: Cocoon \
				 error for provider='{}': {:?}",
				Request.provider_id,
				Error
			);

			Ok(Response::new(GetAuthenticationSessionResponse::default()))
		},
	}
}
