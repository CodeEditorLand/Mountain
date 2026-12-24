//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::GetLanguageStatusItemsImpl: leaf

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
/// Returns every language status item.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn GetLanguageStatusItemsImpl(
		&self,
	) -> Result<Vec<LanguageStatusItem::Struct>, Error_Common::Enum> {
		let Items = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageStatusItems
			.Values();

		let mut Result = Vec::new();

		for Item in Items {
			if let Ok(Parsed) =
				serde_json::from_value::<LanguageStatusItem::Struct>(Item)
			{
				Result.push(Parsed);
			}
		}

		Ok(Result)
	}
}
