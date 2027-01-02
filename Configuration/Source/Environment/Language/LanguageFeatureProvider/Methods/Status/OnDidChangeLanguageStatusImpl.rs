//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::OnDidChangeLanguageStatusImpl: subscribes to language status item changes

impl MountainEnvironment {
	/// Subscribes to language status item changes.
	pub(crate) async fn OnDidChangeLanguageStatusImpl(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"languages.onDidChangeLanguageStatus",

			ListenerHandle,
		);

		Ok(())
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
