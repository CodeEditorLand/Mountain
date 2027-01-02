//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::ProvideSemanticTokensFullWithPrevious: provides full-document semantic tokens, forwarding the renderer's previous result id string to the matching `SemanticTokens` provider

impl MountainEnvironment {
	/// Provides full-document semantic tokens, forwarding the renderer's
	/// previous result id string to the matching `SemanticTokens` provider.
	///
	/// The `Registry::ContractRegistryTrait` method has no previous-result-id
	/// parameter (the typed gRPC callers cannot supply one), so the JSON IPC
	/// and MainThread effect paths reach this inherent helper instead.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideSemanticTokensFullWithPrevious(
		&self,

		DocumentURI: Url,

		PreviousResultID: Option<String>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideSemanticTokensFull::Fn(
			self,
			DocumentURI,
			PreviousResultID,
		)
		.await
	}
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			LanguageStatusItem,
			Location,
			Position,
			ProviderType,
			SyntaxHighlighting,
			TextEdit,
		},
		Registry,
		Registry::ContractRegistryTrait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
use super::super::super::Support::FeatureMethods;
