//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Documents::MatchImpl: leaf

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

use super::super::super::Support::Registration;
impl MountainEnvironment {
/// Returns the match score of `SelectorDTO` against the document at `URI`
	/// with `LanguageID`.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn MatchImpl(
		&self,

		SelectorDTO:Value,

		URI:Url,

		LanguageID:String,
	) -> Result<u32, Error_Common::Enum> {
		let Registration =
			crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct {
				ExtensionIdentifier:Value::Null,

				Handle:0,

				Options:None,

				ProviderType:ProviderType::Enum::Hover,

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
