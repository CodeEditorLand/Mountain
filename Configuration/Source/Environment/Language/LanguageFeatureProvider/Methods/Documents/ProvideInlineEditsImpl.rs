//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::ProvideInlineEditsImpl: leaf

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
/// Provides inline edits for the range at `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: the compiled extension host exposes no
	/// `$provideInlineEdits` protocol method, so there is no backend to call.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn ProvideInlineEditsImpl(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Err(Error_Common::Enum::NotImplemented {
			FeatureName:"LanguageFeature::ProvideInlineEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideInlineEdits method \
			              exists in the compiled extension host)"
				.to_string(),
		})
	}
}
