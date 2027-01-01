//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideCompletions: provides completion items at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>,
//!   <CancellationToken>) -> Result<Option<CompletionList::DTOCompletionList>,
//!   Error_Common::Enum>`: finds the matching `Completion` provider and invokes
//!   `InvokeProvider::Dispatch::Fn::Fn` with `[handle, tagged URI, one-based
//!   position, wire context, cancellation token]`, then deserialises a non-null
//!   reply into `CompletionList::DTOCompletionList`.
//! - `MUST` send the position through `Wire::Position` and the context as the
//!   extHost wire shape `{triggerKind: 0|1, triggerCharacter?}` (mechanism:
//!   `Wire::Position` and the `serde_json::Map` built from the DTO); the Common
//!   `TriggerKind` discriminants (1/2) are not the extHost wire values.
//! - `MUST` send a `None` cancellation token as JSON `null`.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` and `Value::is_null`).
//! - Refuses a reply that does not deserialise into
//!   `CompletionList::DTOCompletionList` with
//!   `Error_Common::Enum::SerializationError` (mechanism:
//!   `serde_json::from_value` `Result` mapped with `map_err`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate completion fields beyond deserialisation into
//!   `CompletionList::DTOCompletionList`.
//! - Does not distinguish an absent provider from a `null` reply.
//! - The typed reply expects `CompletionList::DTOCompletionList`; the extHost
//!   returns its compressed suggest DTO, so protocol callers use
//!   `ProviderLookup::Lookup::ProvideRawValue::Fn` instead.

/// Provides completion items for the given position through the matching
/// `Completion` provider.
///
/// # Errors
///
/// Returns `Error_Common::Enum::SerializationError` when a non-null reply does
/// not deserialise into `CompletionList::DTOCompletionList`; propagates
/// provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: Url,

	position_dto: Position::DTOPosition,

	context_dto: CompletionContext::DTOCompletionContext,

	cancellation_token_value: Option<Value>,
) -> Result<Option<CompletionList::DTOCompletionList>, Error_Common::ErrorCommon>
{
	let mut WireContext = Map::new();

	WireContext.insert(
		"triggerKind".to_string(),

		json!(match context_dto.TriggerKind {
			CompletionContext::TriggerKind::CompletionContextTriggerKind::TriggerCharacter => 1u8,

			CompletionContext::TriggerKind::CompletionContextTriggerKind::Invoke => 0u8,
		}),
	);

	if let Some(TriggerCharacter) = &context_dto.TriggerCharacter {
		WireContext
			.insert("triggerCharacter".to_string(), json!(TriggerCharacter));
	}

	let Some(response) = super::super::super::super::Forward::Request::Fn(
		Environment,
		ProviderType::DTOProviderType::Completion,
		&document_uri,
		vec![
			json!({ "external": document_uri.to_string(), "$mid": 1 }),
			super::super::super::super::Wire::Position::Fn(&position_dto),
			Value::Object(WireContext),
			cancellation_token_value.unwrap_or_else(|| json!(null)),
		],
	)
	.await?
	else {
		return Ok(None);
	};

	serde_json::from_value(response).map_err(|error| {
		Error_Common::ErrorCommon::SerializationError {
			Description: format!(
				"Failed to deserialize CompletionList::DTOCompletionList: {}",
				error
			),
		}
	})
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{
		CompletionContext,
		CompletionList,
		Position,
		ProviderType,
	},
};
use serde_json::{Map, Value, json};
use url::Url;
