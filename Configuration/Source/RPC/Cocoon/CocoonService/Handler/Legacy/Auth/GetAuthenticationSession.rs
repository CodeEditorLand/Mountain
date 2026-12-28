//! # LibraryMountain::RPC::Cocoon::CocoonService::Auth::GetAuthenticationSession: session lookup
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) ->
//!   Result<Response<GetAuthenticationSessionResponse>, Status>`: looks up a
//!   registered `Authentication` provider whose selector encodes
//!   `Request.provider_id`, forwards `[provider_id, scopes,
//!   {clearSessionPreference, createIfNone, forceNewSession:false}]` to
//!   `ExtHostAuthentication$getSession` with a 10 s timeout, and maps `{id,
//!   accessToken, account{label,id}, scopes}` into the response.
//! - Refuses a missing provider, a `null` reply, or a Cocoon request error by
//!   returning the default empty response (mechanism: `match` on
//!   `bool`/`Result`, never `Err`).
//! - `MUST NOT` return a gRPC `Status` error on provider or Cocoon failure.
//!
//! ## Limits
//!
//! - Does not create or persist a session in Mountain; session state lives in
//!   Cocoon.
//! - Does not retry the Cocoon request.
//! - Does not support `forceNewSession: true`; it always sends false.

/// Fetches an authentication session from Cocoon for `Request.provider_id`.
///
/// Returns `Ok` on every path; a missing provider, a `null` reply, or a Cocoon
/// error yields the default empty response.
pub async fn Fn(
	Service:&Struct,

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

	match Service
		.Environment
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
		}) {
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

	match SendRequest::Fn(
		"cocoon-main",

		"ExtHostAuthentication$getSession".to_string(),

		json!([
			Request.provider_id,

			Request.scopes,

			{
				"clearSessionPreference": Request.clear_session_preference,
				"createIfNone": Request.create_if_none,
				"forceNewSession": false,
			}
		]),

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

			dev_log!(
				"cocoon",

				"[CocoonService] get_authentication_session: session id='{}' \
				 for provider='{}'",
				id,

				Request.provider_id
			);

			Ok(Response::new(GetAuthenticationSessionResponse {
				access_token,
				account_id:M!(Session
				|> Key("account")
				|> Child("id")
				|> Texted
				|> Default)
				.to_string(),
				account_label,
				id,
				scopes:M!(Session
				|> Key("scopes")
				|> Listed
				|> Map(|arr| {
					arr.iter()
						.filter_map(|s| s.as_str())
						.map(|s| s.to_string())
						.collect::<Vec<String>>()
				})
				|> Default),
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

use Common::LanguageFeature::DTO::ProviderType;

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{
	GetAuthenticationSessionRequest,
	GetAuthenticationSessionResponse,
};

use crate::{
	RPC::CocoonService::Struct,
	Vine::Client::Dispatch::SendRequest,
	dev_log,
};
