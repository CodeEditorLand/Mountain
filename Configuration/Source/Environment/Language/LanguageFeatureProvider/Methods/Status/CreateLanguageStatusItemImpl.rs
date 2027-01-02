//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Status::CreateLanguageStatusItemImpl: creates a language status item and returns its handle

impl MountainEnvironment {
	/// Creates a language status item and returns its handle.
	pub(crate) async fn CreateLanguageStatusItemImpl(
		&self,

		ID: String,

		SelectorDTO: Value,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = crate::MainThreadNext!(State.NextLanguageStatusID) as u32;

		crate::MainThreadWrite!(

		State
			.LanguageStatusItems, Insert(Handle.to_string(), serde_json::to_value(&LanguageStatusItem::DTOLanguageStatusItem {
			AccessibilityInformation:None,

			Busy:false,

			Command:None,

			Detail:None,

			ID,

			Name:None,

			Selector:SelectorDTO,

			Severity:LanguageStatusItem::LanguageStatusSeverity::LanguageStatusItemLanguageStatusSeverity::Information,

			Text:String::new(),
		})?));

		Ok(Handle)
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
