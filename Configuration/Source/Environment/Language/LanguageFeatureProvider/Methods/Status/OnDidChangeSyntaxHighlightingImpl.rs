//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::OnDidChangeSyntaxHighlightingImpl: subscribes to syntax-highlighting changes

impl MountainEnvironment {
	/// Subscribes to syntax-highlighting changes.
	pub(crate) async fn OnDidChangeSyntaxHighlightingImpl(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"languages.onDidChangeSyntaxHighlighting",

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
