//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::ProvideInlineEditsImpl: provides inline edits for the range at `DocumentURI`

impl MountainEnvironment {
	/// Provides inline edits for the range at `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: no Cocoon reverse route exists for
	/// `$provideInlineEdits`, so there is no backend this provider-kind path
	/// can safely forward to. The compiled Rest/generated facts list no
	/// `ExtHostLanguageFeaturesShape.$provideInlineEdits` method, the
	/// generated transport manifest has no
	/// `Reverse/$provideInlineEdits/Request` entry, and Cocoon's reverse table
	/// explicitly retires the method (`Protocol/Reverse.ts` "retired" note and
	/// `Protocol/Reverse/Route/Value/ReverseNotifications.ts`). Adding a route
	/// here would fabricate a protocol method the extension host does not
	/// implement; a real path first needs the upstream ext-host method and a
	/// matching Cocoon reverse handler.
	pub(crate) async fn ProvideInlineEditsImpl(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Err(Error_Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::ProvideInlineEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideInlineEdits method \
			              exists in the compiled extension host)"
				.to_string(),
		})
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
