//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::ProvideMappedEditsImpl: provides mapped edits for `CodeBlocks` in the document at `DocumentURI`

impl MountainEnvironment {
	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: no vanilla `$provideMappedEdits` reverse
	/// route exists to forward through. The compiled Rest/generated facts list
	/// no `ExtHostLanguageFeaturesShape.$provideMappedEdits` method, the
	/// generated transport manifest has no
	/// `Reverse/$provideMappedEdits/Request` entry, and Cocoon's reverse table
	/// explicitly retires the method (`Protocol/Reverse.ts` "retired" note and
	/// `Protocol/Reverse/Route/Value/ReverseNotifications.ts`). Upstream
	/// mapped edits use `ExtHostCodeMapper.$mapCode` on
	/// `ExtHostCodeMapperShape`, which has a different request shape and its
	/// own provider-handle registry (`MainThread.Services.CodeMapperProviders`
	/// and `CodeMapperProgress`, fed by `registerCodeMapperProvider`, not by
	/// the `ProviderRegistration` `MappedEdits` handle); Cocoon classifies
	/// `mainThreadChatCodeMapper.js.$mapCode` as a workbench-only callback, not
	/// a reverse route (`Protocol/Generated/ReversePolicy.ts`), so no Cocoon
	/// sender exists for Mountain to call. A real path would first need a
	/// Cocoon `ExtHostCodeMapper$mapCode` reverse route and an adapter for that
	/// request/handle shape.
	pub(crate) async fn ProvideMappedEditsImpl(
		&self,

		DocumentURI: Url,

		CodeBlocks: Vec<String>,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let _ = (DocumentURI, CodeBlocks, ContextDTO);

		Err(Error_Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::ProvideMappedEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideMappedEdits method; \
			              mapped edits use ExtHostCodeMapper.$mapCode with its \
			              own handle registry)"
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
