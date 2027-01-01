//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideHover: provides hover information at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>) ->
//!   Result<Option<HoverResult::DTOHoverResult>, Error_Common::Enum>`: finds
//!   the matching `Hover` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI, position]`,
//!   then deserialises a non-null reply into `HoverResult::DTOHoverResult`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into
//!   `HoverResult::DTOHoverResult` with
//!   `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate hover contents beyond deserialisation into
//!   `HoverResult::DTOHoverResult`.
//! - Does not distinguish an absent provider from a `null` reply.
//! - This typed `Registry::ProvideHover` path carries only URI and position:
//!   the gRPC `ProvideHoverRequest` has no `HoverContext` field, so Cocoon's
//!   reverse route supplies `undefined` for context (the cancellation token is
//!   padded by Cocoon). The raw Track `provideHover` arm used by the workbench
//!   does forward the ext-host `HoverContext` (`includeDeclaration`,
//!   `verbosity`).

/// Provides hover information for the given position through the matching
/// `Hover` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `HoverResult::DTOHoverResult`; propagates
/// provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: Url,

	position_dto: Position::DTOPosition,
) -> Result<Option<HoverResult::DTOHoverResult>, Error_Common::ErrorCommon> {
	let Some(response) = super::super::super::super::Forward::Request::Fn(
		Environment,
		ProviderType::DTOProviderType::Hover,
		&document_uri,
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::super::super::super::Wire::Position::Fn(&position_dto),
		],
	)
	.await?
	else {
		return Ok(None);
	};

	serde_json::from_value(response).map_err(|error| {
		Error_Common::ErrorCommon::SerializationError {
			Description: format!(
				"Failed to deserialize HoverResult::DTOHoverResult: {}",
				error
			),
		}
	})
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{HoverResult, Position, ProviderType},
};
use serde_json::json;
use url::Url;
