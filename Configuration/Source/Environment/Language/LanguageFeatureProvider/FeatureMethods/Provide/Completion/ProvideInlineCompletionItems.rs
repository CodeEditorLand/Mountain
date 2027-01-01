//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Provide::Completion::ProvideInlineCompletionItems: provides inline completion items at a position
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DocumentURI>, <Position>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>`: finds the matching
//!   `InlineCompletion` provider and invokes `InvokeProviderMethod::Fn` with
//!   the exact `$provideInlineCompletions` method and `[handle, tagged URI,
//!   one-based position, context]`.
//! - `MUST` send the position through `Wire::Position` (one-based `{lineNumber,
//!   column}`) and normalise the context's `selectedSuggestionInfo.range`
//!   through `Wire::Context`.
//! - `MUST` bind the context's `requestId` (when present) as
//!   `MountainEnvironment::WithRequestIdentifier` around the forward so
//!   `language:cancelRequest` can cancel the in-flight ghost-text request, and
//!   record the returned list under `(handle, pid)` with that request id
//!   (mechanism: `Lifecycle::RecordInlineList`).
//! - `MUST` annotate the reply and each item with `_providerHandle` so the Sky
//!   bridge can echo the handle on `$handleInlineCompletion*` and
//!   `$freeInlineCompletionsList` callbacks (mechanism:
//!   `Resolve::RecordAndAnnotate`).
//! - `MUST` free an empty list (`items: []`) immediately through
//!   `$freeInlineCompletionsList` with reason `{ "kind": "empty" }`: an empty
//!   list has no item that triggers Sky's dispose path, so it would otherwise
//!   leak the extHost cache entry.
//! - Refuses a missing provider or a `null` reply by returning `Ok(None)`
//!   (mechanism: `match` on `Option` and `Value::is_null`).
//! - Refuses a lookup or forward error as `Err(Error_Common::Enum)` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - Does not validate the context or reply; both are forwarded or returned
//!   as-is.
//! - Does not distinguish an absent provider from a `null` reply.

/// Provides inline completion items for the given position through the matching
/// `InlineCompletion` provider.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Common::LanguageFeature::DTO::Position::DTOPosition,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {

	let RequestIdentifier = context_dto
		.get("requestId")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string);

	let Parameters = vec![
		json!({ "external": document_uri.to_string(), "$mid": 1 }),

		super::super::super::super::Wire::Position::Fn(&position_dto),

		super::super::super::super::Wire::Context::Fn(&context_dto),
	];

	// `$provideInlineCompletions` is the exact
	// `ExtHostLanguageFeaturesShape` method name.
	let Outcome = if let Some(Identifier) = RequestIdentifier.clone() {
		Environment
			.WithRequestIdentifier(Some(Identifier), async move {
				super::super::super::super::Forward::Request_Method_With_Handle::Fn(
					Environment,

					ProviderType::DTOProviderType::InlineCompletion,

					&document_uri,

					"$provideInlineCompletions",

					Parameters,
				)
				.await
			})
			.await?
	} else {
		// Keep any request id bound by the effect layer when the wire
		// carries none (mechanism: `WithRequestIdentifier` is not nested).
		super::super::super::super::Forward::Request_Method_With_Handle::Fn(
			Environment,

			ProviderType::DTOProviderType::InlineCompletion,

			&document_uri,

			"$provideInlineCompletions",

			Parameters,
		)
		.await?
	};

	let (Handle, Response) = Outcome;

	Ok(match Response {
		Some(Reply) => {
			let PID = Reply.get("pid").and_then(Value::as_u64);

			let HasItems = Reply
				.get("items")
				.and_then(Value::as_array)
				.map(|Items| !Items.is_empty())
				.unwrap_or(false);

			if let (Some(Handle), Some(PID)) = (Handle, PID) {
				if HasItems {
					crate::Environment::LanguageFeatureProvider::Lifecycle::Registry::Sessions::RecordInlineList::Fn(
						Handle,

						PID,

						RequestIdentifier,
					);
				}
			}

			let Annotated =
				super::super::super::super::Resolve::RecordAndAnnotate::Fn(
					ProviderType::DTOProviderType::InlineCompletion,

					Handle,

					Reply,
				);

			// An empty list has no item that triggers Sky's dispose path, so
			// free the extHost cache immediately instead of leaking it.
			if !HasItems {
				if let (Some(Handle), Some(PID)) = (Handle, PID) {
					crate::Environment::LanguageFeatureProvider::Lifecycle::Registry::Sessions::ReleaseInlineList::Fn(
						Handle,

						PID,
					);

					let _ = super::super::super::super::Resolve::InlineLifecycle::Fn(
						"$freeInlineCompletionsList",

						vec![
							json!(Handle),

							json!(PID),

							json!({ "kind": "empty" }),
						],
					)
					.await;
				}
			}

			Some(Annotated)
		},

		None => None,
	})
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};

use serde_json::{Value, json};

use url::Url;
