//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::NotifyLanguageIds: leaf

impl MountainEnvironment {
/// Sends `$acceptLanguageIds` to `cocoon-main` with the current language
	/// registry.
	///
	/// Fire-and-forget: a missing extension host or a transport failure is
	/// logged and swallowed so the caller's registry update still succeeds.
	pub(crate) async fn NotifyLanguageIds(&self) {
		let Ids = self.KnownLanguageIds();

		if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptLanguageIds".to_string(),
			json!({ "ids": Ids }),
		)
		.await
		{
			dev_log!(
				"languages",
				"warn: [LanguageFeatureProvider] $acceptLanguageIds notify \
				 failed: {:?}",
				Error
			);
		}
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
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
