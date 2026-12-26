//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::CompletionItemsRaw: fn

/// Forwards the raw `$provideCompletionItems` call and records the completion
/// session under the provider handle.
///
/// # Errors
///
/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
pub(crate) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,

	token_value:Value,
) -> Result<Option<Value>, Error_Common::Enum> {

	let (Handle, Response) =
		super::super::super::Forward::Request_With_Handle::Fn(
			Environment,

			ProviderType::Enum::Completion,

			&document_uri,

			vec![
				json!({ "external": document_uri.to_string(), "$mid": 1 }),

				super::super::super::Wire::Position::Fn(&position_dto),

				context_dto,

				token_value,
			],
		)
		.await?;

	Ok(Response.map(|Reply| {
		RecordAndAnnotate::Fn(ProviderType::Enum::Completion, Handle, Reply)
	}))
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

use super::{super::Annotation::RecordAndAnnotate, Fn};
