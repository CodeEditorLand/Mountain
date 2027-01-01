//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Navigation::ProvideReferences: provides reference locations at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Vec<Location::DTOLocation>>, Error_Common::Enum>`: finds the
//!   matching `References` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI, one-based
//!   position, context]`, then maps a non-null extHost location DTO reply into
//!   `Vec<Location::DTOLocation>` through `Wire::Locations`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into `Vec<Location::DTOLocation>`
//!   with `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or locations beyond deserialisation into
//!   `Vec<Location::DTOLocation>`.
//! - Does not distinguish an absent provider from a `null` reply.

/// Finds reference locations for the given position through the matching
/// `References` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `Vec<Location::DTOLocation>`; propagates provider-lookup and
/// forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::DTOPosition,

	context_dto:Value,
) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon> {

	let Some(response) = super::super::super::super::Forward::Request::Fn(
		Environment,

		ProviderType::DTOProviderType::References,

		&document_uri,

		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),

			super::super::super::super::Wire::Position::Fn(&position_dto),

			context_dto,
		],
	)
	.await?
	else {
		return Ok(None);
	};

	super::super::super::super::Wire::Locations::Fn(&response)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::SerializationError {
				Description:"Failed to map extHost location DTOs into \
			 Vec<Location::DTOLocation>"
					.to_string(),
			}
		})
		.map(Some)
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Location, Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;
