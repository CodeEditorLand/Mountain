//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::CreateLanguageStatusItemImpl: leaf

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
/// Creates a language status item and returns its handle.
	pub(in crate::Environment::Language::LanguageFeatureProvider) async fn CreateLanguageStatusItemImpl(
		&self,

		ID:String,

		SelectorDTO:Value,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = State.NextLanguageStatusID.Next() as u32;

		let Item = LanguageStatusItem::Struct {
			AccessibilityInformation:None,

			Busy:false,

			Command:None,

			Detail:None,

			ID,

			Name:None,

			Selector:SelectorDTO,

			Severity:LanguageStatusItem::LanguageStatusSeverity::Information,

			Text:String::new(),
		};

		State
			.LanguageStatusItems
			.Insert(Handle.to_string(), serde_json::to_value(&Item)?);

		Ok(Handle)
	}
}
