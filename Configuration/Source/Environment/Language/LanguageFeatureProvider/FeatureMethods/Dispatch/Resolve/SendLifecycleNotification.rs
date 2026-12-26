//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Resolve::SendLifecycleNotification: fn

/// Sends one lifecycle notification with a literal extHost method name so the
/// static reverse audit can map every sender.
///
/// Every arm here is a fire-and-forget `SendNotification` (release callbacks
/// and inline-completion handle notifications), not a request/reply provider
/// invocation: there is no reply to await, no registration lookup and no
/// derived catalog invocation surface. Under `ReactorProviders` these stay on
/// the notification path instead of the provider proactor.
pub(crate) async fn Fn(Method:&str, Args:Value) {

	if let Err(Error) = match Method {
		"$releaseCompletionItems" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseCompletionItems".to_string(),

				Args,
			)
			.await
		},

		"$releaseCodeActions" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseCodeActions".to_string(),

				Args,
			)
			.await
		},

		"$releaseInlayHints" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseInlayHints".to_string(),

				Args,
			)
			.await
		},

		"$releaseDocumentLinks" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseDocumentLinks".to_string(),

				Args,
			)
			.await
		},

		"$releaseWorkspaceSymbols" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseWorkspaceSymbols".to_string(),

				Args,
			)
			.await
		},

		"$releasePasteEdits" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releasePasteEdits".to_string(),

				Args,
			)
			.await
		},

		"$releaseDocumentOnDropEdits" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseDocumentOnDropEdits".to_string(),

				Args,
			)
			.await
		},

		"$releaseCodeLenses" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseCodeLenses".to_string(),

				Args,
			)
			.await
		},

		"$releaseHover" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseHover".to_string(),

				Args,
			)
			.await
		},

		"$releaseSignatureHelp" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseSignatureHelp".to_string(),

				Args,
			)
			.await
		},

		"$releaseDocumentSemanticTokens" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseDocumentSemanticTokens".to_string(),

				Args,
			)
			.await
		},

		"$releaseCallHierarchy" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseCallHierarchy".to_string(),

				Args,
			)
			.await
		},

		"$releaseTypeHierarchy" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$releaseTypeHierarchy".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionDidShow" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionDidShow".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionPartialAccept" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionPartialAccept".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionEndOfLifetime" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionEndOfLifetime".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionRejection" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionRejection".to_string(),

				Args,
			)
			.await
		},

		"$freeInlineCompletionsList" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$freeInlineCompletionsList".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionSetCurrentModelId" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionSetCurrentModelId".to_string(),

				Args,
			)
			.await
		},

		"$handleInlineCompletionSetProviderOption" => {
			crate::Vine::Client::Dispatch::SendNotification::Fn(
				CocoonSideCar::Const.to_string(),

				"$handleInlineCompletionSetProviderOption".to_string(),

				Args,
			)
			.await
		},

		_ => {
			dev_log!(
				"language",

				"warn: [Resolve] unknown lifecycle notification '{}'",

				Method
			);

			return;
		},
	} {
		dev_log!(
			"language",

			"warn: [Resolve] lifecycle notification '{}' failed: {}",

			Method,

			Error
		);
	}
}

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::{Position, ProviderType},
};

use serde_json::{Value, json};

use url::Url;

use crate::{Environment::LanguageFeatureProvider::Lifecycle, dev_log};

use super::{CocoonSideCar, Fn};
