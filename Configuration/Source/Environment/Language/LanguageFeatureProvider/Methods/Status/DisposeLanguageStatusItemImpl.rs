//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::DisposeLanguageStatusItemImpl: disposes the language status item identified by `Handle`

impl MountainEnvironment {
	/// Disposes the language status item identified by `Handle`.
	pub(crate) async fn DisposeLanguageStatusItemImpl(
		&self,

		Handle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.LanguageStatusItems,
			Remove(&Handle.to_string())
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
