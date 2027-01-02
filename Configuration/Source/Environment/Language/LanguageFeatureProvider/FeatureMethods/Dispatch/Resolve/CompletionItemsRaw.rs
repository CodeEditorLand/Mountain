//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::CompletionItemsRaw: forwards the raw `$provideCompletionItems` call across matching providers and records the session under the replying provider's handle

/// Forwards the raw `$provideCompletionItems` call across every matching
/// completion provider and records the completion session under the handle of
/// the provider whose reply is returned.
///
/// Upstream queries all completion providers registered for a document and
/// merges their results. A single relay reply can carry only one provider's
/// extHost cache session, so this walks the matching providers in ascending
/// handle order and returns the first reply that actually contains completion
/// items, falling back to the first non-null empty reply when none does. That
/// keeps a narrow provider registered ahead of the language's main completion
/// provider (for example a directive-comment or JSDoc-only provider that
/// answers `[]` outside its context) from masking the real completions.
///
/// # Errors
///
/// Propagates provider-lookup failures as `Error_Common::Enum`. A provider
/// forward failure is logged and the next matching provider is tried.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri: Url,

	position_dto: Position::DTOPosition,

	context_dto: Value,

	token_value: Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
	let Matching = crate::Environment::Language::LanguageFeatureProvider::ProviderLookup::Lookup::GetMatchingProviders::Fn(
		Environment,

		&document_uri,

		ProviderType::DTOProviderType::Completion,
	)
	.await?;

	if Matching.is_empty() {
		return Ok(None);
	}

	let TaggedURI = json!({ "$mid": 1, "external": document_uri.to_string() });

	let WirePosition = super::super::super::Wire::Position::Fn(&position_dto);

	let mut FirstEmpty: Option<(u32, Value)> = None;

	for registration in Matching {
		let Handle = registration.Handle;

		let Reply = match super::super::super::InvokeProvider::Dispatch::Fn::Fn(
			Environment,
			&registration,
			vec![
				json!(Handle),
				TaggedURI.clone(),
				WirePosition.clone(),
				context_dto.clone(),
				token_value.clone(),
			],
		)
		.await
		{
			Ok(Reply) => Reply,

			Err(Error) => {
				dev_log!(
					"language",
					"warn: completion provider handle {} failed: {:?}",
					Handle,
					Error
				);

				continue;
			},
		};

		if Reply.is_null() {
			continue;
		}

		if IsCompletionReplyEmpty(&Reply) {
			if FirstEmpty.is_none() {
				FirstEmpty = Some((Handle, Reply));
			}

			continue;
		}

		return Ok(Some(super::super::Annotation::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::Completion,
			Some(Handle),
			Reply,
		)));
	}

	Ok(FirstEmpty.map(|(Handle, Reply)| {
		super::super::Annotation::RecordAndAnnotate::Fn(
			ProviderType::DTOProviderType::Completion,
			Some(Handle),
			Reply,
		)
	}))
}

/// Whether a completion reply carries no items in any of the shapes the relay
/// accepts: the extHost compressed suggest DTO (`b`), an explicit
/// `suggestions`/`items` list, or a bare array.
fn IsCompletionReplyEmpty(Reply: &Value) -> bool {
	match Reply {
		Value::Array(Items) => Items.is_empty(),

		Value::Object(Object) => {
			if let Some(Value::Array(Items)) = Object.get("b") {
				Items.is_empty()
			} else if let Some(Value::Array(Items)) = Object.get("suggestions")
			{
				Items.is_empty()
			} else if let Some(Value::Array(Items)) = Object.get("items") {
				Items.is_empty()
			} else {
				false
			}
		},

		_ => false,
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};
use serde_json::{Value, json};
use url::Url;

use crate::dev_log;
