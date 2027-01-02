//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::MatchImpl: returns the match score of `SelectorDTO` against the document at `URI` with `LanguageID`

impl MountainEnvironment {
	/// Returns the match score of `SelectorDTO` against the document at `URI`
	/// with `LanguageID`.
	pub(crate) async fn MatchImpl(
		&self,

		SelectorDTO: Value,

		URI: Url,

		LanguageID: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let Registration =
			crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO {
				ExtensionIdentifier:Value::Null,

				Handle:0,

				Options:None,

				ProviderType:ProviderType::DTOProviderType::Hover,

				Selector:SelectorDTO,

				SideCarIdentifier:String::new(),
			};

		Ok(if Registration.MatchesSelector(URI.as_str(), &LanguageID) {
			1
		} else {
			0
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
use super::super::super::Support::Registration;
