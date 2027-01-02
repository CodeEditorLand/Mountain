//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::SetLanguageConfigurationImpl: stores the language configuration for `LanguageID` and emits `sky://language/configure`

impl MountainEnvironment {
	/// Stores the language configuration for `LanguageID` and emits
	/// `sky://language/configure`.
	pub(crate) async fn SetLanguageConfigurationImpl(
		&self,

		LanguageID: String,

		Configuration: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.LanguageConfigurations,
			Insert(LanguageID.clone(), Configuration.clone())
		);

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::LanguageConfigure.AsStr(),
			json!({
				"configuration": Configuration,
				"languageId": LanguageID,
			}),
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
