//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Languages::TokensAtPosition: forward a token-at-position query to Sky
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   reads `resource` (the ext-host `URIComponents` value) and `position` (`{
//!   lineNumber, column }`) from the positional Relay array `[resource,
//!   position]` or the named object, awaits Sky's
//!   `sky://language/tokensAtPosition` round-trip, and replies with Sky's `{
//!   type, range }` value verbatim (`null` when the upstream model lookup
//!   returns `undefined`, which the ext host treats as no result).
//! - `MUST` await the renderer reply and preserve the upstream result shape
//!   (mechanism: `SendUserInterfaceRequest` + `.await`).
//! - Refuses a missing `resource` or `position`, a Sky `{ "Error": ... }`
//!   sentinel, or a relay failure with code `-32000` and
//!   `"language.tokensAtPosition: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not tokenize in Mountain; Sky runs the upstream workbench
//!   `MainThreadLanguages.$tokensAtPosition` against the live `IModelService`.
//! - Waits up to the shared `SendUserInterfaceRequest` timeout; Cocoon's Relay
//!   times out an unanswered extension call earlier.

/// Forwards one token-at-position query to Sky.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Resource =
		match super::super::Parameters::Field::At::Fn(&Params, "resource", 0) {
			Some(Resource) if !Resource.is_null() => (*Resource).clone(),

			_ => {
				return super::super::FileSystem::Result::Err::Fn(
					RequestID,

					-32000,

					"language.tokensAtPosition: missing resource".to_string(),
				);
			},
		};

	let Position =
		match super::super::Parameters::Field::At::Fn(&Params, "position", 1) {
			Some(Position) if !Position.is_null() => (*Position).clone(),

			_ => {
				return super::super::FileSystem::Result::Err::Fn(
					RequestID,

					-32000,

					"language.tokensAtPosition: missing position".to_string(),
				);
			},
		};

	let Payload = json!({
		"position": Position,
		"resource": Resource,
	});

	match SendUserInterfaceRequest(
		Environment,

		SkyEvent::Enum::LanguageTokensAtPosition.AsStr(),

		Payload,
	)
	.await
	{
		Ok(Reply) => {
			match Reply.get("Error").and_then(Value::as_str) {
				Some(Message) => {
					super::super::FileSystem::Result::Err::Fn(
						RequestID,

						-32000,

						format!("language.tokensAtPosition: {}", Message),
					)
				},

				None => {
					super::super::FileSystem::Result::Ok::Fn(RequestID, &Reply)
				},
			}
		},

		Err(Error) => {
			super::super::FileSystem::Result::Err::Fn(
				RequestID,

				-32000,

				format!("language.tokensAtPosition: {}", Error),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Vine::Generated::GenericResponse;

use Common::IPC::SkyEvent;

use crate::Environment::{
	MountainEnvironment::MountainEnvironment,
	UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn as SendUserInterfaceRequest,
};
