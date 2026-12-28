//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Languages::ComputeFullSyntaxHighlighting: forward a full-document tokenization request to Sky
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   reads `source` and `languageId` from the positional Relay array `[source,
//!   languageId]` or the named object, awaits Sky's
//!   `sky://language/computeFullSyntaxHighlighting` round-trip, and replies
//!   with Sky's `{ tokens, colorMap }` value verbatim.
//! - `MUST` await the renderer reply and preserve the upstream result shape
//!   (mechanism: `SendUserInterfaceRequest` + `.await`).
//! - Refuses a Sky `{ "Error": ... }` sentinel or relay failure with code
//!   `-32000` and `"language.computeFullSyntaxHighlighting: <Error>"`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not tokenize in Mountain; Sky runs the upstream workbench
//!   `MainThreadLanguages.$computeFullSyntaxHighlighting`.
//! - Waits up to the shared `SendUserInterfaceRequest` timeout; Cocoon's Relay
//!   times out an unanswered extension call earlier.

/// Forwards one full-document syntax-highlighting request to Sky.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let Source =
		super::super::Parameters::Field::Text::Fn(&Params, "source", 0);

	let LanguageID =
		super::super::Parameters::Field::Text::Fn(&Params, "languageId", 1);

	let Payload = json!({
		"languageId": LanguageID,
		"source": Source,
	});

	match SendUserInterfaceRequest(
		Environment,

		SkyEvent::Enum::LanguageComputeFullSyntaxHighlighting.AsStr(),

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

						format!(
							"language.computeFullSyntaxHighlighting: {}",

							Message
						),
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

				format!("language.computeFullSyntaxHighlighting: {}", Error),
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
