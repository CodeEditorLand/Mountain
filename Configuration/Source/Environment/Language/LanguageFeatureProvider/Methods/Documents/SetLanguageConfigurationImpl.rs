//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::SetLanguageConfigurationImpl: leaf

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
/// Stores the language configuration for `LanguageID` and emits
	/// `sky://language/configure`.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn SetLanguageConfigurationImpl(
		&self,

		LanguageID:String,

		Configuration:Value,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageConfigurations
			.Insert(LanguageID.clone(), Configuration.clone());

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::LanguageConfigure.AsStr(),
			json!({
				"configuration": Configuration,
				"languageId": LanguageID,
			}),
		);

		Ok(())
	}
}
