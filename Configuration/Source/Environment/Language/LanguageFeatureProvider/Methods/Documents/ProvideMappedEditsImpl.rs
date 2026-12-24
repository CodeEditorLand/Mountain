//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::ProvideMappedEditsImpl: leaf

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
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
impl MountainEnvironment {
/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: mapped edits are served by the chat
	/// `ExtHostCodeMapper.$mapCode` protocol, which has a different request
	/// shape and provider-handle registry, so this provider-kind path cannot
	/// forward.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn ProvideMappedEditsImpl(
		&self,

		DocumentURI:Url,

		CodeBlocks:Vec<String>,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let _ = (DocumentURI, CodeBlocks, ContextDTO);

		Err(Error_Common::Enum::NotImplemented {
			FeatureName:"LanguageFeature::ProvideMappedEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideMappedEdits method; \
			              mapped edits use ExtHostCodeMapper.$mapCode with its \
			              own handle registry)"
				.to_string(),
		})
	}
}
