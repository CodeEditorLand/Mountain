//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::ProvideDocumentRangeSemanticTokensWithPrevious: provides range semantic tokens, carrying the renderer's previous result id string for the per-document-range cache invariant

impl MountainEnvironment {
	/// Provides range semantic tokens, carrying the renderer's previous result
	/// id string for the per-document-range cache invariant.
	///
	/// The compiled extHost `$provideDocumentRangeSemanticTokens(handle,
	/// resource, range, token)` has no previous-result-id parameter, so the
	/// feature method forwards only the range to Cocoon.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideDocumentRangeSemanticTokensWithPrevious(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,

		PreviousResultID: Option<String>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideDocumentRangeSemanticTokens::Fn(
			self,
			DocumentURI,
			RangeDTO,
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
